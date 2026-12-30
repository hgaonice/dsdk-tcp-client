//! Windows 原生打开/保存文件对话框封装（直接调用 comdlg32.dll，零额外第三方依赖）

use std::path::PathBuf;

#[cfg(windows)]
#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: isize,
    h_instance: isize,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: isize,
    lp_template_name: *const u16,
    pv_reserved: *mut core::ffi::c_void,
    dw_reserved: u32,
    flags_ex: u32,
}

#[cfg(windows)]
#[link(name = "comdlg32")]
unsafe extern "system" {
    fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> i32;
    fn GetSaveFileNameW(ofn: *mut OpenFileNameW) -> i32;
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn run_dialog(is_save: bool, title: &str, default_name: &str) -> Option<PathBuf> {
    let mut file_buf = vec![0u16; 4096];
    let def_wide: Vec<u16> = default_name.encode_utf16().collect();
    let copy_len = def_wide.len().min(file_buf.len() - 1);
    file_buf[..copy_len].copy_from_slice(&def_wide[..copy_len]);

    let filter: Vec<u16> = "代扣文本文件 (*.TXT;*.txt)\0*.TXT;*.txt\0所有文件 (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title_w = to_wide_null(title);
    let ext_w = to_wide_null("TXT");
    // OFN_EXPLORER | OFN_PATHMUSTEXIST | (OFN_FILEMUSTEXIST / OFN_OVERWRITEPROMPT) | OFN_NOCHANGEDIR
    let flags = if is_save { 0x0008_080A } else { 0x0008_1808 };

    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: 0,
        h_instance: 0,
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: std::ptr::null(),
        lpstr_title: title_w.as_ptr(),
        flags,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: ext_w.as_ptr(),
        l_cust_data: 0,
        lpfn_hook: 0,
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };

    let ok = unsafe {
        if is_save {
            GetSaveFileNameW(&mut ofn)
        } else {
            GetOpenFileNameW(&mut ofn)
        }
    };
    if ok == 0 {
        return None;
    }
    let nul = file_buf
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(file_buf.len());
    Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..nul])))
}

pub fn pick_open_send_file() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        run_dialog(false, "选择银行代扣送盘文件 (SC*.TXT)", "")
    }
    #[cfg(not(windows))]
    {
        None
    }
}

pub fn pick_save_return_file(default_name: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        run_dialog(true, "保存生成的回盘文件 (YH*.TXT)", default_name)
    }
    #[cfg(not(windows))]
    {
        let _ = default_name;
        None
    }
}
