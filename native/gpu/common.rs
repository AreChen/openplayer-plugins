use std::{os::windows::ffi::OsStringExt,ffi::OsString,path::PathBuf};
use anyhow::{Context as _,Result,ensure};
use openplayer_plugin_sdk::native::{self,Call,Provider,op};
use windows::core::Interface;

unsafe fn directory(call:&Call)->Result<PathBuf>{
    ensure!(!call.directory.is_null() && (1..=32768).contains(&call.directory_len),"Missing runtime directory");
    let path=PathBuf::from(OsString::from_wide(unsafe{std::slice::from_raw_parts(call.directory,call.directory_len as usize)}));
    ensure!(path.is_absolute(),"Expected an absolute runtime directory");
    Ok(path)
}
unsafe fn borrow<T:Interface>(ptr:&*mut std::ffi::c_void)->Result<&T>{
    unsafe{T::from_raw_borrowed(ptr)}.context("Missing D3D12 interface")
}
