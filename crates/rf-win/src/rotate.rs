//! Rotating images 90° like Files' "Rotate left / right".
//!
//! * JPEG (and other formats whose property handler accepts it): only the EXIF orientation
//!   tag changes — lossless, instant, honored by Explorer, Photos, browsers and our own
//!   thumbnails (they come from the shell).
//! * PNG, BMP, TIFF, GIF (single frame), ICO…: the pixels are rotated through WIC and written
//!   back in the same container format (lossless for those formats), via a temp file that
//!   replaces the original only once it is complete.
//!
//! Blocking + COM: call off the UI thread.

use std::path::{Path, PathBuf};

use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Foundation::GENERIC_WRITE;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, IWICImagingFactory, WICBitmapCacheOnLoad, WICBitmapEncoderNoCache, WICBitmapTransformRotate90,
    WICBitmapTransformRotate270, WICDecodeMetadataCacheOnLoad,
};
use windows::Win32::Storage::EnhancedStorage::PKEY_Photo_Orientation;
use windows::Win32::Storage::FileSystem::{REPLACEFILE_IGNORE_MERGE_ERRORS, ReplaceFileW};
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::PropertiesSystem::{GPS_READWRITE, IPropertyStore, SHGetPropertyStoreFromParsingName};
use windows::core::PCWSTR;

use crate::shell::ensure_com;
use crate::wide::wide;

/// Formats we can rotate.
pub fn can_rotate(p: &Path) -> bool {
    let e = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    matches!(e.as_str(), "jpg" | "jpeg" | "jfif" | "jpe" | "png" | "bmp" | "tif" | "tiff" | "gif" | "ico" | "heic" | "webp")
}

fn uses_orientation_tag(p: &Path) -> bool {
    let e = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    matches!(e.as_str(), "jpg" | "jpeg" | "jfif" | "jpe" | "heic")
}

/// Next EXIF orientation after a 90° turn (mirrored variants included).
pub fn next_orientation(cur: u16, clockwise: bool) -> u16 {
    // 1 → 6 → 3 → 8 → 1 (plain); 2 → 7 → 4 → 5 → 2 (mirrored)
    const CW: [(u16, u16); 8] = [(1, 6), (6, 3), (3, 8), (8, 1), (2, 7), (7, 4), (4, 5), (5, 2)];
    let cur = if (1..=8).contains(&cur) { cur } else { 1 };
    if clockwise {
        CW.iter().find(|(a, _)| *a == cur).map_or(6, |(_, b)| *b)
    } else {
        CW.iter().find(|(_, b)| *b == cur).map_or(8, |(a, _)| *a)
    }
}

/// Rotates one image by 90° (clockwise or counter-clockwise).
pub fn rotate(path: &Path, clockwise: bool) -> anyhow::Result<()> {
    anyhow::ensure!(can_rotate(path), crate::tr::tr("Bu dosya türü döndürülemez"));
    ensure_com();
    if uses_orientation_tag(path) {
        match rotate_by_tag(path, clockwise) {
            Ok(()) => return Ok(()),
            // HEIC without a writable handler etc.: fall back to pixels (still lossless for
            // nothing but the container's own codec; JPEG re-encoding is avoided below)
            Err(e) if is_jpeg(path) => return Err(e),
            Err(_) => {}
        }
    }
    rotate_pixels(path, clockwise)
}

fn is_jpeg(p: &Path) -> bool {
    let e = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    matches!(e.as_str(), "jpg" | "jpeg" | "jfif" | "jpe")
}

fn rotate_by_tag(path: &Path, clockwise: bool) -> anyhow::Result<()> {
    let w = wide(path);
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreFromParsingName(PCWSTR(w.as_ptr()), None, GPS_READWRITE)?;
        let cur = store.GetValue(&PKEY_Photo_Orientation).ok().and_then(|v| u16::try_from(&v).ok()).unwrap_or(1);
        let next = next_orientation(cur, clockwise);
        store.SetValue(&PKEY_Photo_Orientation, &PROPVARIANT::from(next))?;
        store.Commit()?;
    }
    Ok(())
}

/// Creates an empty file beside `path` for the turned picture, under a name nothing has yet: a file already there may be the only copy
/// of a picture, left by a swap that failed ([`swap_in`]), and is neither written over nor removed.
fn new_tmp(path: &Path) -> std::io::Result<PathBuf> {
    let mut n = 1;
    loop {
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(if n == 1 { ".rf-rotate.tmp".to_string() } else { format!(".rf-rotate-{n}.tmp") });
        let tmp = path.with_file_name(name);
        match std::fs::File::create_new(&tmp) {
            Ok(_) => return Ok(tmp),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e),
        }
    }
}

fn rotate_pixels(path: &Path, clockwise: bool) -> anyhow::Result<()> {
    // set once this call has made its file: an error before that has nothing to remove
    let mut made: Option<PathBuf> = None;
    let res = (|| -> anyhow::Result<PathBuf> {
        let tmp;
        unsafe {
            let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let src = wide(path);
            let dec = f.CreateDecoderFromFilename(PCWSTR(src.as_ptr()), None, GENERIC_READ, WICDecodeMetadataCacheOnLoad)?;
            anyhow::ensure!(dec.GetFrameCount()? == 1, crate::tr::tr("Çok kareli (animasyonlu) resimler döndürülemez"));
            let container = dec.GetContainerFormat()?;
            let frame = dec.GetFrame(0)?;
            // The picture is decoded into memory once before it is turned (issue 1420: a 25 MB PNG took tens of minutes). Turned by
            // 90 degrees, the rotator asks its source for columns, and a PNG decoder can only go forward through its rows: each strip
            // decoded the picture again from the top, so the time grew far faster than the picture (measured: 1000x750 5.5 s,
            // 2000x1500 43 s, 3000x2250 146 s). From memory any part is at hand at once.
            let pixels = f.CreateBitmapFromSource(&frame, WICBitmapCacheOnLoad)?;
            let rot = f.CreateBitmapFlipRotator()?;
            rot.Initialize(&pixels, if clockwise { WICBitmapTransformRotate90 } else { WICBitmapTransformRotate270 })?;
            let (mut w, mut h) = (0u32, 0u32);
            rot.GetSize(&mut w, &mut h)?;
            let mut fmt = frame.GetPixelFormat()?;
            let (mut dx, mut dy) = (0f64, 0f64);
            let _ = frame.GetResolution(&mut dx, &mut dy);

            let stream = f.CreateStream()?;
            tmp = new_tmp(path)?;
            made = Some(tmp.clone());
            let tw = wide(&tmp);
            stream.InitializeFromFilename(PCWSTR(tw.as_ptr()), GENERIC_WRITE.0)?;
            let enc = f.CreateEncoder(&container, std::ptr::null())?;
            enc.Initialize(&stream, WICBitmapEncoderNoCache)?;
            let mut fe = None;
            let mut props = None;
            enc.CreateNewFrame(&mut fe, &mut props)?;
            let fe = fe.ok_or_else(|| anyhow::anyhow!("encoder frame"))?;
            fe.Initialize(props.as_ref())?;
            fe.SetSize(w, h)?;
            if dx > 0. && dy > 0. {
                let _ = fe.SetResolution(dy, dx);
            }
            fe.SetPixelFormat(&mut fmt)?;
            fe.WriteSource(&rot, std::ptr::null())?;
            fe.Commit()?;
            enc.Commit()?;
        }
        Ok(tmp)
    })();
    let tmp = match res {
        Ok(tmp) => tmp,
        Err(e) => {
            if let Some(tmp) = made {
                let _ = std::fs::remove_file(tmp);
            }
            return Err(e);
        }
    };
    // everything was released above: swap the finished file in (keeps attributes / ACLs)
    swap_in(path, &tmp, |path, tmp| {
        let (pw, tw) = (wide(path), wide(tmp));
        unsafe { ReplaceFileW(PCWSTR(pw.as_ptr()), PCWSTR(tw.as_ptr()), PCWSTR::null(), REPLACEFILE_IGNORE_MERGE_ERRORS, None, None) }
    })
}

/// Puts the finished picture `tmp` in the place of `path` with `replace` (`ReplaceFileW`). WHY a failure is looked at before `tmp`
/// goes: without a backup name Windows can fail when the original is already gone (error 1176, ERROR_UNABLE_TO_MOVE_REPLACEMENT),
/// and `tmp` is then the only copy of the user's picture. It takes the original's name; if that fails too, it stays where it is and
/// the error says where.
fn swap_in(path: &Path, tmp: &Path, replace: impl FnOnce(&Path, &Path) -> windows::core::Result<()>) -> anyhow::Result<()> {
    let Err(e) = replace(path, tmp) else { return Ok(()) };
    match path.symlink_metadata() {
        Ok(_) => {
            let _ = std::fs::remove_file(tmp);
            anyhow::bail!(crate::tr::tr("Resim değiştirilemedi: {error}").replace("{error}", &e.to_string()));
        }
        Err(gone) if gone.kind() == std::io::ErrorKind::NotFound && std::fs::rename(tmp, path).is_ok() => {
            log::warn!("rotate: {} was gone after a failed replace ({e}); the turned picture took its name", path.display());
            Ok(())
        }
        // (also when the original cannot be looked at, on a share that went away: it may be gone)
        Err(_) => anyhow::bail!(
            crate::tr::tr("Resim değiştirilemedi: {error}. Döndürülmüş resim burada duruyor: {path}")
                .replace("{error}", &e.to_string())
                .replace("{path}", &tmp.display().to_string())
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_cycle() {
        let mut o = 1;
        for _ in 0..4 {
            o = next_orientation(o, true);
        }
        assert_eq!(o, 1);
        assert_eq!(next_orientation(1, true), 6);
        assert_eq!(next_orientation(1, false), 8);
        assert_eq!(next_orientation(next_orientation(5, true), false), 5);
    }

    /// A folder with a picture and its turned copy, as they are just before the swap.
    fn before_swap(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("rf-rotate-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (p, tmp) = (dir.join("t.png"), dir.join("t.png.rf-rotate.tmp"));
        std::fs::write(&p, b"original").unwrap();
        std::fs::write(&tmp, b"turned").unwrap();
        (dir, p, tmp)
    }

    fn unable_to_move_replacement() -> windows::core::Error {
        windows::Win32::Foundation::ERROR_UNABLE_TO_MOVE_REPLACEMENT.to_hresult().into()
    }

    /// Error 1176: Windows has already removed the original, and the turned copy is the only picture left.
    #[test]
    fn a_swap_that_lost_the_original_puts_the_turned_picture_in_its_place() {
        let (dir, p, tmp) = before_swap("lost");
        let r = swap_in(&p, &tmp, |p, _| {
            std::fs::remove_file(p).unwrap();
            Err(unable_to_move_replacement())
        });
        assert_eq!(std::fs::read(&p).ok().as_deref(), Some(&b"turned"[..]));
        assert!(r.is_ok() && !tmp.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The same with the turned copy held by another program (a virus scanner), so that it cannot be renamed either: it stays,
    /// and the error says where.
    #[test]
    fn a_turned_picture_that_cannot_be_renamed_is_kept_and_named() {
        use std::os::windows::fs::OpenOptionsExt;
        let (dir, p, tmp) = before_swap("held");
        // (reading is shared, renaming and deleting are not)
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&tmp).unwrap();
        let r = swap_in(&p, &tmp, |p, _| {
            std::fs::remove_file(p).unwrap();
            Err(unable_to_move_replacement())
        });
        drop(held);
        assert_eq!(std::fs::read(&tmp).ok().as_deref(), Some(&b"turned"[..]));
        assert!(r.unwrap_err().to_string().contains("t.png.rf-rotate.tmp"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_swap_that_kept_the_original_leaves_only_the_original() {
        let (dir, p, tmp) = before_swap("kept");
        let r = swap_in(&p, &tmp, |_, _| Err(unable_to_move_replacement()));
        assert!(r.is_err());
        assert_eq!(std::fs::read(&p).unwrap(), b"original");
        assert!(!tmp.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A swap that lost the original can leave the turned picture under the temporary name ([`swap_in`]). Rotating the picture again
    /// fails, its file being gone, and must not take that last copy with it.
    #[test]
    fn a_second_rotate_keeps_the_copy_the_first_one_left() {
        let (dir, p, tmp) = before_swap("again");
        std::fs::remove_file(&p).unwrap();
        assert!(rotate(&p, true).is_err());
        assert_eq!(std::fs::read(&tmp).ok().as_deref(), Some(&b"turned"[..]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A JPEG made with WIC: rotating changes only the orientation tag (pixels untouched).
    #[test]
    fn rotates_jpeg_by_tag() {
        use windows::Win32::Graphics::Imaging::{GUID_ContainerFormatJpeg, GUID_WICPixelFormat24bppBGR, WICBitmapCacheOnLoad};
        ensure_com();
        let dir = std::env::temp_dir().join(format!("rf-rotate-jpg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.jpg");
        unsafe {
            let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).unwrap();
            let bmp = f.CreateBitmap(16, 8, &GUID_WICPixelFormat24bppBGR, WICBitmapCacheOnLoad).unwrap();
            let stream = f.CreateStream().unwrap();
            let pw = wide(&p);
            stream.InitializeFromFilename(PCWSTR(pw.as_ptr()), GENERIC_WRITE.0).unwrap();
            let enc = f.CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null()).unwrap();
            enc.Initialize(&stream, WICBitmapEncoderNoCache).unwrap();
            let (mut fe, mut props) = (None, None);
            enc.CreateNewFrame(&mut fe, &mut props).unwrap();
            let fe = fe.unwrap();
            fe.Initialize(props.as_ref()).unwrap();
            fe.SetSize(16, 8).unwrap();
            let mut fmt = GUID_WICPixelFormat24bppBGR;
            fe.SetPixelFormat(&mut fmt).unwrap();
            fe.WriteSource(&bmp, std::ptr::null()).unwrap();
            fe.Commit().unwrap();
            enc.Commit().unwrap();
        }
        let orient = || unsafe {
            let w = wide(&p);
            let s: IPropertyStore =
                SHGetPropertyStoreFromParsingName(PCWSTR(w.as_ptr()), None, windows::Win32::UI::Shell::PropertiesSystem::GPS_DEFAULT).unwrap();
            s.GetValue(&PKEY_Photo_Orientation).ok().and_then(|v| u16::try_from(&v).ok()).unwrap_or(1)
        };
        rotate(&p, true).unwrap();
        assert_eq!(orient(), 6);
        rotate(&p, false).unwrap();
        rotate(&p, false).unwrap();
        assert_eq!(orient(), 8);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A 3×2 BMP rotated clockwise becomes 2×3 with the pixels moved, written in place.
    #[test]
    fn rotates_bmp_pixels() {
        let dir = std::env::temp_dir().join(format!("rf-rotate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.bmp");
        // 24-bit BMP, 3×2, bottom-up rows padded to 4 bytes; top-left pixel red, rest white
        let (w, h) = (3u32, 2u32);
        let row = ((w * 3 + 3) / 4) * 4;
        let mut px = vec![255u8; (row * h) as usize];
        // top row is stored last (bottom-up); first pixel BGR = red
        let top = (row * (h - 1)) as usize;
        px[top..top + 3].copy_from_slice(&[0, 0, 255]);
        let mut f = Vec::new();
        f.extend_from_slice(b"BM");
        f.extend_from_slice(&(54 + px.len() as u32).to_le_bytes());
        f.extend_from_slice(&[0; 4]);
        f.extend_from_slice(&54u32.to_le_bytes());
        f.extend_from_slice(&40u32.to_le_bytes());
        f.extend_from_slice(&(w as i32).to_le_bytes());
        f.extend_from_slice(&(h as i32).to_le_bytes());
        f.extend_from_slice(&1u16.to_le_bytes());
        f.extend_from_slice(&24u16.to_le_bytes());
        f.extend_from_slice(&[0; 24]);
        f.extend_from_slice(&px);
        std::fs::write(&p, &f).unwrap();

        rotate(&p, true).unwrap();
        let out = std::fs::read(&p).unwrap();
        let ow = i32::from_le_bytes(out[18..22].try_into().unwrap());
        let oh = i32::from_le_bytes(out[22..26].try_into().unwrap()).abs();
        assert_eq!((ow, oh), (2, 3));
        assert!(!dir.join("t.bmp.rf-rotate.tmp").exists());

        // a file that already has the temporary name is not this rotation's: it is neither written over nor removed
        let kept = dir.join("t.bmp.rf-rotate.tmp");
        std::fs::write(&kept, b"kept").unwrap();
        rotate(&p, false).unwrap();
        assert_eq!(std::fs::read(&kept).ok().as_deref(), Some(&b"kept"[..]));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2, "the picture and the kept file");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
