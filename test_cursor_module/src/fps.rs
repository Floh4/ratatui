// a module to set the fps
use std::thread::sleep;
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct Fps {
    pub frame_count: u64,
    fps: Duration,
    start: Instant,
}

pub trait SetFps<T> {
    fn set_fps(&mut self, fps: T);
}

impl Default for Fps {
    fn default() -> Self {
        let in_seconds: f64 = 1.0 / 60.0;
        let duration = Duration::new(0, (in_seconds * 1_000_000_000.0).round() as u32);
        Fps {
            frame_count: 0,
            fps: duration,
            start: Instant::now(),
        }
    }
}

impl From<u32> for Fps {
    fn from(value: u32) -> Self {
        let in_seconds: f64 = 1.0 / value as f64;
        let duration = Duration::new(0, (in_seconds * 1_000_000_000.0).round() as u32);
        Fps {
            fps: duration,
            ..Default::default()
        }
    }
}

impl From<f32> for Fps {
    fn from(value: f32) -> Self {
        let in_seconds: f64 = 1.0 / value as f64;
        let duration = Duration::new(0, (in_seconds * 1_000_000_000.0).round() as u32);
        Fps {
            fps: duration,
            ..Default::default()
        }
    }
}

impl From<f64> for Fps {
    fn from(value: f64) -> Self {
        let in_seconds: f64 = 1.0 / value;
        let duration = Duration::new(0, (in_seconds * 1_000_000_000.0).round() as u32);
        Fps {
            fps: duration,
            ..Default::default()
        }
    }
}

impl SetFps<u32> for Fps {
    fn set_fps(&mut self, fps: u32) {
        let in_seconds: f64 = 1.0 / fps as f64;
        let duration = Duration::new(0, (in_seconds * 1_000_000_000.0).round() as u32);
        self.fps = duration;
    }
}

impl SetFps<f32> for Fps {
    fn set_fps(&mut self, fps: f32) {
        let in_seconds: f64 = 1.0 / fps as f64;
        let duration = Duration::new(0, (in_seconds * 1_000_000_000.0).round() as u32);
        self.fps = duration;
    }
}

impl SetFps<f64> for Fps {
    fn set_fps(&mut self, fps: f64) {
        let in_seconds: f64 = 1.0 / fps;
        let duration = Duration::new(0, (in_seconds * 1_000_000_000.0).round() as u32);
        self.fps = duration;
    }
}

impl Fps {
    // function to start in the loop
    pub fn start(&mut self) {
        self.start = Instant::now();
    }

    // function at the end of the loop
    pub fn sleep(&mut self) {
        let elapsed = self.start.elapsed();
        let sleep_time = self.fps.checked_sub(elapsed).unwrap_or(Duration::new(0, 0));
        self.frame_count += 1;
        sleep(sleep_time);
    }

    // function that does everything automatically
    pub fn tick(&mut self, fps: f64) {
        let in_seconds = 1.0 / fps;
        let duration = Duration::new(0, (in_seconds * 1_000_000_000.0).round() as u32);
        self.fps = duration;
        self.sleep();
        self.start();
    }
}
