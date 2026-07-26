use anyhow::{anyhow, Result};
use windows::core::PCWSTR;
use windows::Win32::Graphics::Gdi::{
    ChangeDisplaySettingsExW, EnumDisplaySettingsW, CDS_RESET, CDS_UPDATEREGISTRY,
    DEVMODEW, DISP_CHANGE_SUCCESSFUL, DM_PELSHEIGHT, DM_PELSWIDTH, ENUM_CURRENT_SETTINGS,
};

pub fn low_graphics() -> Result<()> {
    set_resolution(1280, 720)
}

pub fn high_graphics() -> Result<()> {
    set_resolution(1920, 1080)
}

fn set_resolution(width: u32, height: u32) -> Result<()> {
    unsafe {
        let mut devmode: DEVMODEW = std::mem::zeroed();
        devmode.dmSize = std::mem::size_of::<DEVMODEW>() as u16;

        if !EnumDisplaySettingsW(PCWSTR::null(), ENUM_CURRENT_SETTINGS, &mut devmode).as_bool() {
            return Err(anyhow!("Не удалось получить текущие настройки экрана"));
        }

        devmode.dmPelsWidth = width;
        devmode.dmPelsHeight = height;
        devmode.dmFields |= DM_PELSWIDTH | DM_PELSHEIGHT;

        // Применяем настройки.
        let result = ChangeDisplaySettingsExW(
            PCWSTR::null(),
            Some(&devmode as *const DEVMODEW),
            None,
            CDS_UPDATEREGISTRY | CDS_RESET,
            None,
        );

        if result == DISP_CHANGE_SUCCESSFUL {
            Ok(())
        } else {
            Err(anyhow!(
                "Ошибка смены разрешения на {}x{}: код {}",
                width,
                height,
                result.0
            ))
        }
    }
}