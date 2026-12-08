unsafe extern "C" {
    fn pc_audio_get_volume() -> i32;
    fn pc_audio_is_muted() -> bool;
    fn pc_audio_set_volume(volume: u32);
    fn pc_audio_set_muted(muted: bool);
}

pub fn volume() -> u32 {
    unsafe { pc_audio_get_volume() }.clamp(0, 100) as u32
}

pub fn muted() -> bool {
    unsafe { pc_audio_is_muted() }
}

pub fn set_volume(volume: u32) {
    unsafe { pc_audio_set_volume(volume.min(100)) }
}

pub fn set_muted(muted: bool) {
    unsafe { pc_audio_set_muted(muted) }
}
