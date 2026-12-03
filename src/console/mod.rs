mod bench_render;
mod import_larapaper;
mod inspire;
mod password_reset;

use laravel::schedule::{self, Schedule};

use crate::models::DeviceLog;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(DeviceLog::prune).name("prune-device-logs").weekly();
}
