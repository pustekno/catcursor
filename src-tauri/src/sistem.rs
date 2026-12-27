//! Yang ditanyakan ke Windows: lamanya diam, layar penuh, letak kursor, dan BANYAKNYA tombol ditekan.
//! Tombol yang mana tidak pernah keluar dari berkas ini, tidak disimpan, dan tidak dikirim.
#[cfg(windows)]
pub fn diam() -> u64 {
    use windows_sys::Win32::{System::SystemInformation::GetTickCount, UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO}};
    let mut i = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe { if GetLastInputInfo(&mut i) == 0 { 0 } else { (GetTickCount().wrapping_sub(i.dwTime) / 1000) as u64 } }
}

/// Presentasi, permainan layar penuh, atau layar terkunci.
#[cfg(windows)]
pub fn sibuk() -> bool {
    use windows_sys::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_BUSY, QUNS_NOT_PRESENT, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN};
    let mut k = 0;
    unsafe { SHQueryUserNotificationState(&mut k) == 0 && [QUNS_NOT_PRESENT, QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE].contains(&k) }
}

/// Letak kursor, dan apakah tombol kirinya sedang ditekan.
#[cfg(windows)]
pub fn kursor() -> Option<(f64, f64, bool)> {
    use windows_sys::Win32::{Foundation::POINT, UI::{Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON}, WindowsAndMessaging::GetCursorPos}};
    let mut p = POINT { x: 0, y: 0 };
    unsafe { (GetCursorPos(&mut p) != 0).then(|| (p.x as f64, p.y as f64, GetAsyncKeyState(VK_LBUTTON as i32) < 0)) }
}

/// Penghitung ketukan papan ketik.
pub struct Ketukan([bool; 256]);

impl Default for Ketukan {
    fn default() -> Self { Self([false; 256]) }
}

impl Ketukan {
    /// Banyaknya tombol yang baru ditekan sejak dipanggil terakhir. Tombol yang ditahan dihitung sekali.
    #[cfg(windows)]
    pub fn baru(&mut self) -> u32 {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        // 1-6 tombol tetikus; 16-18 sama dengan Shift, Ctrl, dan Alt kiri-kanan (160-165).
        (8..=254usize).filter(|n| !(16..=18).contains(n)).filter(|&n| {
            let kini = unsafe { GetAsyncKeyState(n as i32) } < 0;
            let naik = kini && !self.0[n];
            self.0[n] = kini;
            naik
        }).count() as u32
    }
    #[cfg(not(windows))]
    pub fn baru(&mut self) -> u32 { 0 }
}

#[cfg(not(windows))]
pub fn kursor() -> Option<(f64, f64, bool)> { None }
#[cfg(not(windows))]
pub fn diam() -> u64 { 0 }
#[cfg(not(windows))]
pub fn sibuk() -> bool { false }
