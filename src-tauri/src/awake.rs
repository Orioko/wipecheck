use std::marker::PhantomData;

use windows_sys::Win32::System::Power::{ES_CONTINUOUS, ES_SYSTEM_REQUIRED, SetThreadExecutionState};

/// The PC does not fall asleep until this is dropped. The screen may still turn off.
/// Windows remembers the wish for the thread that made it, so it cannot move to another one.
pub struct Awake(PhantomData<*const ()>);

impl Awake {
    pub fn start() -> Self {
        // SAFETY: the function takes a number and changes nothing in this process.
        unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) };
        Self(PhantomData)
    }
}

impl Drop for Awake {
    fn drop(&mut self) {
        // SAFETY: as above.
        unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Windows answers with the wish that was in force before.
    fn exchange(wish: u32) -> u32 {
        // SAFETY: as above.
        unsafe { SetThreadExecutionState(wish) }
    }

    #[test]
    fn the_pc_may_sleep_again_after_the_work() {
        let work = Awake::start();
        assert_eq!(exchange(ES_CONTINUOUS | ES_SYSTEM_REQUIRED), ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
        drop(work);
        assert_eq!(exchange(ES_CONTINUOUS), ES_CONTINUOUS);
    }
}
