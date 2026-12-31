use std::collections::VecDeque;
use std::sync::Mutex;

/// This is a simple fixed-sized RingBuffer that permits overflowing
///
/// This is designed for situations where you want to continuously write to the buffer, then at
/// any time retrieve all data currently stored. Useful when handling an audio sample buffer!
pub struct RingBuffer<T> {
    capacity: usize,
    buffer: Mutex<VecDeque<T>>,
}

impl<T: Clone + Copy + Default> RingBuffer<T> {
    pub fn new(size: usize) -> Self {
        Self {
            capacity: size,
            buffer: Mutex::new(VecDeque::with_capacity(size)),
        }
    }

    pub fn write_into(&self, data: &[T]) -> anyhow::Result<()> {
        if self.capacity == 0 || data.is_empty() {
            return Ok(());
        }

        let mut buf = self
            .buffer
            .lock()
            .map_err(|_| anyhow::anyhow!("RingBuffer mutex poisoned"))?;

        if data.len() >= self.capacity {
            buf.clear();
            let start = data.len() - self.capacity;
            buf.extend(data[start..].iter().copied());
            return Ok(());
        }

        let overflow = (buf.len() + data.len()).saturating_sub(self.capacity);
        if overflow > 0 {
            buf.drain(..overflow);
        }
        buf.extend(data.iter().copied());
        Ok(())
    }

    pub fn read_buffer(&self) -> anyhow::Result<Vec<T>> {
        let buf = self
            .buffer
            .lock()
            .map_err(|_| anyhow::anyhow!("RingBuffer mutex poisoned"))?;
        Ok(buf.iter().copied().collect())
    }

    #[allow(dead_code)]
    pub fn read_and_clear_buffer(&self) -> anyhow::Result<Vec<T>> {
        let mut buf = self
            .buffer
            .lock()
            .map_err(|_| anyhow::anyhow!("RingBuffer mutex poisoned"))?;
        Ok(buf.drain(..).collect())
    }

    pub fn clear(&self) {
        if let Ok(mut buf) = self.buffer.lock() {
            buf.clear();
        }
    }
}
