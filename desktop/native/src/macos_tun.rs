//! No macOS privileged TUN bridge has been installed or validated. The
//! uninhabited manager makes it impossible to report a synthetic success.
use std::{net::Ipv4Addr,path::{Path,PathBuf}};
const UNAVAILABLE:&str="macOS TUN 尚未完成授权及网络保护验证";
pub enum TunManager {}
pub fn available_for_preview(_: &Path)->bool{false}
pub fn physical_dns()->Result<Ipv4Addr,String>{Err(UNAVAILABLE.into())}
impl TunManager{
    pub fn new(_:PathBuf,_:&Path)->Result<Self,String>{Err(UNAVAILABLE.into())}
    pub fn prepare(&mut self)->Result<(),String>{match *self{}}
    pub fn start_prepared(&mut self,_:u16)->Result<(),String>{match *self{}}
    pub fn set_protection(&self,_:bool)->Result<(),String>{match *self{}}
    pub fn protection_healthy(&self)->bool{match *self{}}
    pub fn ready(&self)->bool{match *self{}}
    pub fn ready_with_protection(&self,_:bool)->bool{match *self{}}
    pub fn stop(&self)->Result<(),String>{match *self{}}
}
