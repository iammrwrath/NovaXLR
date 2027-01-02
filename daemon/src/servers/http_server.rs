use actix_cors::Cors;
use actix_multipart::Multipart;
use actix_web::dev::ServerHandle;
use actix_web::http::header::ContentType;
use actix_web::middleware::Condition;
use actix_web::web::Data;
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, get, post, web};
use actix_ws::{AggregatedMessage, CloseCode, CloseReason, Session};
use anyhow::{Result, anyhow};
use enum_map::EnumMap;
use futures_util::StreamExt;
use include_dir::{Dir, include_dir};
use jsonpath_rust::JsonPath;
use log::{debug, error, info, warn};
use mime_guess::MimeGuess;
use mime_guess::mime::IMAGE_PNG;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::{Component, PathBuf};
use std::sync::Arc;
use std::{env, fs};
use tokio::sync::broadcast::Sender as BroadcastSender;
use tokio::sync::oneshot::Sender;
use tokio::sync::{RwLock, oneshot};

use crate::PatchEvent;
use crate::files::{FilePaths, find_file_in_path};
use goxlr_ipc::{
    DaemonRequest, DaemonResponse, DaemonStatus, HttpSettings, Scribble, WebsocketRequest,
    WebsocketResponse,
};
use goxlr_scribbles::get_scribble_png;
use goxlr_types::FaderName;

use crate::primary_worker::{DeviceCommand, DeviceSender};
use crate::servers::server_packet::handle_packet;

const WEB_CONTENT: Dir = include_dir!("./daemon/web-content/");

struct AppData {
    usb_tx: DeviceSender,
    broadcast_tx: BroadcastSender<PatchEvent>,
    file_paths: FilePaths,

    scribble_state: EnumMap<FaderName, ScribbleState>,
    app_update: Arc<RwLock<AppUpdateProgress>>,
}

#[derive(Debug, Clone, Default, Serialize)]
struct AppUpdateProgress {
    status: String,
    progress: u8,
    downloaded_bytes: u64,
    total_bytes: u64,
    error: Option<String>,
}

#[derive(serde::Deserialize)]
struct AppUpdateInstallRequest {
    download_url: String,
    #[serde(default)]
    asset_urls: Vec<String>,
}

#[derive(Debug, Default)]
struct ScribbleState {
    scribble_config: Option<Scribble>,
    png_data: Option<Vec<u8>>,
}

pub async fn spawn_http_server(
    usb_tx: DeviceSender,
    handle_tx: Sender<Result<Option<ServerHandle>>>,
    broadcast_tx: tokio::sync::broadcast::Sender<PatchEvent>,
    settings: HttpSettings,
    file_paths: FilePaths,
) {
    // Create the AppData ONCE, outside the closure
    let app_data = Data::new(RwLock::new(AppData {
        broadcast_tx: broadcast_tx.clone(),
        usb_tx: usb_tx.clone(),
        file_paths: file_paths.clone(),
        scribble_state: EnumMap::default(),
        app_update: Arc::new(RwLock::new(AppUpdateProgress {
            status: "idle".to_string(),
            ..Default::default()
        })),
    }));

    let server = HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin_fn(|origin, _req_head| {
                let Ok(origin_str) = origin.to_str() else {
                    return false;
                };
                let Some(rest) = origin_str.strip_prefix("http://") else {
                    return false;
                };
                let host = rest.split(':').next().unwrap_or("");
                let port_ok = match rest.split_once(':') {
                    None => true,
                    Some((_, port)) => !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()),
                };
                port_ok && (host == "127.0.0.1" || host == "localhost")
            })
            .allow_any_method()
            .allow_any_header()
            .max_age(300);
        App::new()
            .wrap(Condition::new(settings.cors_enabled, cors))
            .app_data(app_data.clone())
            .service(websocket)
            .service(execute_command)
            .service(get_devices)
            .service(get_sample)
            .service(get_scribble)
            .service(get_path)
            .service(upload_firmware)
            .service(get_app_update_status)
            .service(install_app_update)
            .default_service(web::to(default))
    })
    .bind((settings.bind_address.clone(), settings.port));

    if let Err(e) = server {
        // Log the Error Message..
        warn!("Unable to Start HTTP Server: {}", e);

        // Let 'Upstream' know an error has occurred
        let _ = handle_tx.send(Err(anyhow!(e)));

        // Give up :D
        return;
    }

    // Run the server..
    let server = server.unwrap().run();
    info!(
        "Started GoXLR configuration interface at http://{}:{}/",
        settings.bind_address.as_str(),
        settings.port,
    );

    // Let upstream know we're running...
    let _ = handle_tx.send(Ok(Some(server.handle())));

    // Wait for the server to exit with its reason
    let result = server.await;
    if result.is_err() {
        error!("HTTP Server Stopped with Error: {}", result.err().unwrap());
        return;
    }

    info!("HTTP Server Stopped.");
}

#[derive(Serialize)]
struct WsResponse(WebsocketResponse);

#[get("/api/websocket")]
async fn websocket(
    app_data: Data<RwLock<AppData>>,
    req: HttpRequest,
    body: web::Payload,
) -> Result<HttpResponse, actix_web::Error> {
    let (response, mut session, msg_stream) = actix_ws::handle(&req, body)?;

    let data = app_data.read().await;
    let mut usb_tx = data.usb_tx.clone();
    let mut broadcast_rx = data.broadcast_tx.subscribe();

    // Spawn the handler (this is now where we do stuff)
    actix_web::rt::spawn(async move {
        let mut msg_stream = msg_stream.aggregate_continuations();

        let close_reason = loop {
            tokio::select! {
                res = broadcast_rx.recv() => {
                    match res {
                        Ok(patch) => {
                            let message = WsResponse(WebsocketResponse {
                                id: u64::MAX,
                                data: DaemonResponse::Patch(patch.data),
                            });
                            if let Err(e) = send_response(message, &mut session).await {
                                break e;
                            }
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
                            warn!("WebSocket broadcast receiver lagged by {} messages", skipped);
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                            break None;
                        }
                    }
                }
                Some(Ok(msg)) = msg_stream.next() => {
                    match msg {
                        AggregatedMessage::Ping(msg) => {
                            if let Err(e) = session.pong(&msg).await {
                                error!("Failed to send Pong: {}", e);
                                break Some(CloseReason {
                                    code: CloseCode::Error,
                                    description: Some(format!("Failed to Send Pong: {}", e)),
                                });
                            };
                        }
                        AggregatedMessage::Text(msg) => {
                            match serde_json::from_slice::<WebsocketRequest>(msg.as_ref()) {
                                Ok(request) => {
                                    let request_id = request.id;
                                    let result = handle_packet(request.data, &mut usb_tx).await;
                                    let response = match result {
                                        Ok(resp) => {
                                            match resp {
                                                DaemonResponse::Ok => {
                                                    WsResponse(WebsocketResponse {
                                                        id: request_id,
                                                        data: DaemonResponse::Ok,
                                                    })
                                                }
                                                DaemonResponse::Error(error) => {
                                                    WsResponse(WebsocketResponse {
                                                        id: request_id,
                                                        data: DaemonResponse::Error(error),
                                                    })
                                                }
                                                DaemonResponse::Status(status) => {
                                                    WsResponse(WebsocketResponse {
                                                        id: request_id,
                                                        data: DaemonResponse::Status(status),
                                                    })
                                                }
                                                DaemonResponse::MicLevel(level) => {
                                                    WsResponse(WebsocketResponse {
                                                        id: request_id,
                                                        data: DaemonResponse::MicLevel(level),
                                                    })
                                                }
                                                _ => {
                                                    // This should never fucking happen
                                                    break Some(CloseReason {
                                                        code: CloseCode::Abnormal,
                                                        description: Some("Unexpected Message Type".to_string()),
                                                    });
                                                }
                                            }
                                        },
                                        Err(error) => {
                                            WsResponse(WebsocketResponse {
                                                id: request_id,
                                                data: DaemonResponse::Error(error.to_string()),
                                            })
                                        }
                                    };
                                    if let Err(e) = send_response(response, &mut session).await {
                                        break e;
                                    }
                                }
                                Err(error) => {
                                    // Ok, we weren't able to deserialise the request into a proper object, we
                                    // now need to confirm whether it was at least valid JSON with a request id
                                    warn!("Error Deserialising Request to Object: {}", error);
                                    warn!("Original Request: {}", msg);

                                    debug!("Attempting Low Level request Id Extraction..");
                                    let request: serde_json::Result<Value> = serde_json::from_str(msg.as_ref());
                                    match request {
                                        Ok(value) => {
                                            if let Some(request_id) = value["id"].as_u64() {
                                                let response = WsResponse(WebsocketResponse {
                                                    id: request_id,
                                                    data: DaemonResponse::Error(error.to_string()),
                                                });
                                                if let Err(e) = send_response(response, &mut session).await {
                                                    break e;
                                                }
                                            } else {
                                                warn!("id missing, Cannot continue. Closing connection");
                                                let error = CloseReason {
                                                    code: CloseCode::Invalid,
                                                    description: Some(String::from(
                                                        "Missing or invalid Request ID",
                                                    )),
                                                };
                                                break Some(error);
                                            }
                                        }
                                        Err(error) => {
                                            warn!("JSON structure is invalid, closing connection.");
                                            let error = CloseReason {
                                                code: CloseCode::Invalid,
                                                description: Some(error.to_string()),
                                            };
                                            break Some(error);
                                        }
                                    }
                                }
                            }
                        }
                        AggregatedMessage::Binary(_) => {
                            error!("Received Binary Message, aborting!");
                            break Some(CloseReason {
                                code: CloseCode::Unsupported,
                                description: Some("Binary is not Supported".to_string()),
                            });
                        }
                        AggregatedMessage::Pong(_) => {}
                        AggregatedMessage::Close(reason) => {
                            break reason;
                        }
                    }
                }
                else => {
                    break None;
                }
            }
        };

        let _ = session.close(close_reason).await;
    });

    Ok(response)
}

/// Serialises and sends a WsResponse to a Session
async fn send_response(res: WsResponse, session: &mut Session) -> Result<(), Option<CloseReason>> {
    match serde_json::to_string(&res) {
        Ok(text) => {
            if let Err(e) = session.text(text).await {
                error!("Failed to send response: {}", e);
                return Err(Some(CloseReason {
                    code: CloseCode::Error,
                    description: Some(e.to_string()),
                }));
            }
        }
        Err(e) => {
            error!("Failed to serialize response: {}", e);
            return Err(Some(CloseReason {
                code: CloseCode::Error,
                description: Some(format!("Serialization Error: {}", e)),
            }));
        }
    }
    Ok(())
}

// So, fun note, according to the actix manual, web::Json uses serde_json to deserialise, good
// news everybody! So do we.. :)
#[post("/api/command")]
async fn execute_command(
    request: web::Json<DaemonRequest>,
    app_data: Data<RwLock<AppData>>,
) -> HttpResponse {
    let mut usb_tx = app_data.read().await.usb_tx.clone();

    // Errors propagate weirdly in the javascript world, so send all as OK, and handle there.
    match handle_packet(request.0, &mut usb_tx).await {
        Ok(result) => HttpResponse::Ok().json(result),
        Err(error) => HttpResponse::Ok().json(DaemonResponse::Error(error.to_string())),
    }
}

#[get("/api/get-devices")]
async fn get_devices(app_data: Data<RwLock<AppData>>) -> HttpResponse {
    if let Ok(response) = get_status(app_data).await {
        return HttpResponse::Ok().json(&response);
    }
    HttpResponse::InternalServerError().finish()
}

#[get("/api/path")]
async fn get_path(app_data: Data<RwLock<AppData>>, req: HttpRequest) -> HttpResponse {
    let params = web::Query::<HashMap<String, String>>::from_query(req.query_string());
    if let Ok(params) = params {
        if let Some(path) = params.get("path") {
            if let Ok(status) = get_status(app_data).await {
                if let Ok(value) = serde_json::to_value(status) {
                    if let Ok(result) = value.query(path) {
                        return HttpResponse::Ok().json(result);
                    } else {
                        warn!("Invalid Path Provided..");
                    }
                } else {
                    warn!("Unable to Parse DaemonStatus..");
                }
            } else {
                warn!("Unable to Fetch Daemon Status..");
            }
        } else {
            warn!("Path Parameter Not Found..");
        }
    } else {
        warn!("Unable to Parse Parameters..");
    }

    HttpResponse::InternalServerError().finish()
}

#[get("/files/scribble/{serial}/{fader}.png")]
async fn get_scribble(
    path: web::Path<(String, FaderName)>,
    app_data: Data<RwLock<AppData>>,
) -> HttpResponse {
    let serial = &path.0;
    let fader = path.1;

    let final_width = 128;
    let final_height = 64;

    // Now we need to grab the DaemonResponse to get the layout of the scribble
    let mut usb_tx = app_data.read().await.usb_tx.clone();
    let request = DaemonRequest::GetStatus;

    // Pull out the scribble configuration from the Daemon Status
    let scribble =
        handle_packet(request, &mut usb_tx)
            .await
            .ok()
            .and_then(|response| match response {
                DaemonResponse::Status(status) => status
                    .mixers
                    .get(serial)
                    .and_then(|mixer| mixer.fader_status[fader].scribble.clone()),
                _ => None,
            });

    if scribble.is_none() {
        return HttpResponse::NotFound().finish();
    }

    let mut data = app_data.write().await;
    let state = &data.scribble_state[fader];
    if state.scribble_config == scribble && state.png_data.is_some() {
        // If we already have the PNG data, return it.
        if let Some(png_data) = &data.scribble_state[fader].png_data {
            debug!("Returning Cached Scribble Image for {} - {}", serial, fader);
            let mime_type = ContentType(IMAGE_PNG);
            let mut builder = HttpResponse::Ok();
            builder.insert_header(mime_type);
            return builder.body(png_data.clone());
        }
    } else if let Some(scribble) = scribble {
        debug!("Building Scribble Image for {} - {}", serial, fader);
        let scribble_path = data.file_paths.icons.clone();

        let mut icon_path = None;
        if let Some(file) = &scribble.file_name {
            let rel = PathBuf::from(file);
            if !rel.as_os_str().is_empty()
                && rel
                    .components()
                    .all(|part| matches!(part, Component::Normal(_)))
            {
                icon_path = Some(scribble_path.join(rel));
            }
        }

        let png = get_scribble_png(
            icon_path,
            scribble.bottom_text.clone(),
            scribble.left_text.clone(),
            scribble.inverted,
            final_width,
            final_height,
        );

        if let Ok(png) = png {
            data.scribble_state[fader] = ScribbleState {
                scribble_config: Some(scribble.clone()),
                png_data: Some(png.clone()),
            };

            debug!("Creating Image {}x{}", final_width, final_height);

            let mime_type = ContentType(IMAGE_PNG);
            let mut builder = HttpResponse::Ok();
            builder.insert_header(mime_type);
            return builder.body(png);
        }
    }

    debug!("Unable to Build Image: {} - {}", serial, fader);
    HttpResponse::NotFound().finish()
}

#[get("/files/samples/{sample}")]
async fn get_sample(sample: web::Path<String>, app_data: Data<RwLock<AppData>>) -> HttpResponse {
    // Get the Base Samples Path..
    let sample_path = {
        let data = app_data.read().await;
        data.file_paths.samples.clone()
    };

    let sample = sample.into_inner();
    let path = PathBuf::from(sample);

    if path.as_os_str().is_empty()
        || !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        // The path provided attempts to leave the samples dir, reject it.
        return HttpResponse::Forbidden().finish();
    }

    debug!("Attempting to Find {:?} in {:?}", path, sample_path);
    let file = find_file_in_path(sample_path, path);
    if let Some(path) = file {
        debug!("Found at {:?}", path);
        let mime_type = MimeGuess::from_path(path.clone()).first_or_octet_stream();
        match fs::read(&path) {
            Ok(bytes) => {
                let mut builder = HttpResponse::Ok();
                builder.insert_header(ContentType(mime_type));
                return builder.body(bytes);
            }
            Err(e) => {
                warn!("Failed to read sample {:?}: {}", path, e);
                return HttpResponse::InternalServerError().finish();
            }
        }
    }

    HttpResponse::NotFound().finish()
}

#[post("/firmware-upload/{serial}")]
async fn upload_firmware(
    path: web::Path<String>,
    mut payload: Multipart,
    app_data: Data<RwLock<AppData>>,
) -> HttpResponse {
    let serial = path.into_inner();
    if serial.is_empty()
        || !serial
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return HttpResponse::BadRequest().body("Invalid device serial");
    }
    let file_path = env::temp_dir().join(format!("{serial}.bin"));

    let mut field = match payload.next().await {
        Some(Ok(field)) => field,
        Some(Err(e)) => {
            return HttpResponse::InternalServerError()
                .body(format!("Error processing multipart: {e}"));
        }
        None => return HttpResponse::BadRequest().body("No file found in request"),
    };

    let mut file = match File::create(&file_path) {
        Ok(f) => f,
        Err(e) => {
            return HttpResponse::InternalServerError().body(format!("Failed to create file: {e}"));
        }
    };

    while let Some(chunk) = field.next().await {
        match chunk {
            Ok(data) => {
                if let Err(e) = file.write_all(&data) {
                    return HttpResponse::InternalServerError()
                        .body(format!("Failed to write file: {e}"));
                }
            }
            Err(e) => {
                return HttpResponse::InternalServerError()
                    .body(format!("Error reading file chunk: {e}"));
            }
        }
    }

    if let Err(e) = file.flush() {
        return HttpResponse::InternalServerError().body(format!("Failed to flush file: {e}"));
    }
    drop(file);

    // When we get here, the file has been uploaded successfully...
    let usb_tx = app_data.read().await.usb_tx.clone();
    let (tx, rx) = oneshot::channel();

    let _ = usb_tx
        .send(DeviceCommand::RunFirmwareUpdate(
            serial,
            Some(file_path),
            false,
            tx,
        ))
        .await;
    let result = rx.await;
    match result {
        Ok(Ok(())) => HttpResponse::Ok().body(serde_json::to_string(&DaemonResponse::Ok).unwrap()),
        Ok(Err(e)) => HttpResponse::InternalServerError().body(format!("Error Occurred: {e}")),
        Err(e) => HttpResponse::InternalServerError().body(format!("Error Occurred: {e}")),
    }
}

#[get("/api/app-update/status")]
async fn get_app_update_status(app_data: Data<RwLock<AppData>>) -> HttpResponse {
    let progress_lock = app_data.read().await.app_update.clone();
    let state = progress_lock.read().await.clone();
    HttpResponse::Ok().json(state)
}

#[cfg(target_os = "linux")]
fn select_update_url(download_url: &str, asset_urls: &[String]) -> Result<String> {
    let find_ext = |ext: &str, exclude: Option<&str>| {
        asset_urls
            .iter()
            .map(|u| u.trim())
            .find(|u| u.ends_with(ext) && exclude.is_none_or(|ex| !u.contains(ex)))
            .map(str::to_string)
    };

    let selected = if std::path::Path::new("/usr/bin/dpkg").exists() {
        find_ext(".deb", None).or_else(|| {
            let trimmed = download_url.trim();
            trimmed.ends_with(".deb").then(|| trimmed.to_string())
        })
    } else if std::path::Path::new("/usr/bin/zypper").exists() {
        find_ext(".suse.rpm", None).or_else(|| find_ext(".rpm", None))
    } else if std::path::Path::new("/usr/bin/rpm").exists() {
        find_ext(".rpm", Some(".suse.rpm")).or_else(|| find_ext(".rpm", None))
    } else {
        find_ext(".deb", None).or_else(|| find_ext(".rpm", None))
    };

    selected.ok_or_else(|| anyhow!("No compatible Linux package (.deb/.rpm) found in release"))
}

#[cfg(not(target_os = "linux"))]
fn select_update_url(download_url: &str, asset_urls: &[String]) -> Result<String> {
    let _ = asset_urls;
    Ok(download_url.trim().to_string())
}

#[post("/api/app-update/install")]
async fn install_app_update(
    body: web::Json<AppUpdateInstallRequest>,
    app_data: Data<RwLock<AppData>>,
) -> HttpResponse {
    let download_url = match select_update_url(&body.download_url, &body.asset_urls) {
        Ok(url) => url,
        Err(e) => return HttpResponse::BadRequest().body(e.to_string()),
    };
    let allowed = download_url
        .starts_with("https://github.com/iammrwrath/NovaXLR/releases/download/")
        && !download_url.contains("..")
        && !download_url.contains('\\');
    if !allowed {
        return HttpResponse::BadRequest().body("Invalid update download URL");
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = app_data;
        HttpResponse::BadRequest()
            .body("Direct installer execution is only supported on Windows and Linux")
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    {
        let progress_lock = app_data.read().await.app_update.clone();
        {
            let mut state = progress_lock.write().await;
            if state.status == "downloading" || state.status == "installing" {
                return HttpResponse::Conflict().body("Update already in progress");
            }
            state.status = "downloading".to_string();
            state.progress = 0;
            state.downloaded_bytes = 0;
            state.total_bytes = 0;
            state.error = None;
        }

        tokio::spawn(async move {
            if let Err(e) = perform_app_update(download_url, progress_lock.clone()).await {
                error!("App update failed: {}", e);
                let mut state = progress_lock.write().await;
                state.status = "error".to_string();
                state.error = Some(e.to_string());
            } else {
                let mut state = progress_lock.write().await;
                state.status = "idle".to_string();
            }
        });

        HttpResponse::Ok().json(serde_json::json!({ "started": true }))
    }
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
async fn perform_app_update(
    download_url: String,
    progress_lock: Arc<RwLock<AppUpdateProgress>>,
) -> Result<()> {
    let client = reqwest::Client::builder()
        .user_agent("NovaXLR-Updater")
        .build()?;
    let response = client.get(&download_url).send().await?;
    if !response.status().is_success() {
        return Err(anyhow!("Download failed with HTTP {}", response.status()));
    }

    let total_bytes = response.content_length().unwrap_or(0);
    {
        let mut state = progress_lock.write().await;
        state.total_bytes = total_bytes;
    }

    let url_path = download_url.split('?').next().unwrap_or(&download_url);
    let ext = if url_path.ends_with(".deb") {
        "deb"
    } else if url_path.ends_with(".rpm") {
        "rpm"
    } else {
        "exe"
    };
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let filename = format!("NovaXLR-Update-{}-{}.{}", std::process::id(), nonce, ext);
    let installer_path = env::temp_dir().join(&filename);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&installer_path)?;
    let mut downloaded: u64 = 0;
    let mut stream = response.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        file.write_all(&chunk)?;
        downloaded += chunk.len() as u64;

        let mut state = progress_lock.write().await;
        state.downloaded_bytes = downloaded;
        if let Some(pct) = (downloaded * 100).checked_div(total_bytes) {
            state.progress = pct.min(100) as u8;
        }
    }

    file.flush()?;
    drop(file);

    {
        let mut state = progress_lock.write().await;
        state.status = "installing".to_string();
        state.progress = 100;
    }

    #[cfg(target_os = "windows")]
    {
        open::that(&installer_path)?;
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        let path_str = installer_path
            .to_str()
            .ok_or_else(|| anyhow!("Invalid installer path"))?;
        if std::path::Path::new("/usr/bin/pkexec").exists() {
            let args: Vec<&str> = if filename.ends_with(".deb") {
                if std::path::Path::new("/usr/bin/apt-get").exists() {
                    vec!["apt-get", "install", "-y", path_str]
                } else {
                    vec!["dpkg", "-i", path_str]
                }
            } else if std::path::Path::new("/usr/bin/zypper").exists() {
                vec!["zypper", "--non-interactive", "install", path_str]
            } else if std::path::Path::new("/usr/bin/dnf").exists() {
                vec!["dnf", "install", "-y", path_str]
            } else {
                vec!["rpm", "-Uvh", path_str]
            };
            if std::process::Command::new("pkexec")
                .args(&args)
                .spawn()
                .is_ok()
            {
                return Ok(());
            }
        }
        open::that(&installer_path)?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Err(anyhow!(
            "Direct installer execution is only supported on Windows and Linux"
        ))
    }
}

async fn default(req: HttpRequest) -> HttpResponse {
    let path = if req.path() == "/" || req.path() == "" {
        "/index.html"
    } else {
        req.path()
    };
    let path_part = &path[1..path.len()];
    let file = WEB_CONTENT.get_file(path_part);
    if let Some(file) = file {
        let mime_type = MimeGuess::from_path(path).first_or_octet_stream();
        let mut builder = HttpResponse::Ok();
        builder.insert_header(ContentType(mime_type));
        builder.body(file.contents())
    } else {
        HttpResponse::NotFound().finish()
    }
}

async fn get_status(app_data: Data<RwLock<AppData>>) -> Result<DaemonStatus> {
    let mut usb_tx = app_data.read().await.usb_tx.clone();
    let request = DaemonRequest::GetStatus;

    let result = handle_packet(request, &mut usb_tx).await?;
    match result {
        DaemonResponse::Status(status) => Ok(status),
        _ => Err(anyhow!("Unexpected Daemon Status Result: {:?}", result)),
    }
}
