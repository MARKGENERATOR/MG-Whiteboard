//! User-driven state machine. Workers start only after explicit clicks.
//! NotFound means the canonical public update.json was not found, not
//! that the repository or a specific release is necessarily absent.
use std::sync::mpsc::{self,Receiver,TryRecvError};
use crate::{updater,update_dialog};
use egui::Context;
pub const CURRENT_TAG:&str="v2.01.27-r21";
pub enum State{Idle,Checking(Receiver<Result<updater::CheckOutcome,String>>),Available(updater::UpdateRelease),Downloading(Receiver<Result<updater::StagedUpdate,String>>),Ready(updater::StagedUpdate),Current,NotFound,Message{title:&'static str,detail:String,official_page:bool}}
impl Default for State{fn default()->Self{Self::Idle}}
impl State{
 pub fn active(&self)->bool{!matches!(self,Self::Idle)}
 pub fn start_check(ctx:&Context)->Self{let(tx,rx)=mpsc::channel();let wake=ctx.clone();match std::thread::Builder::new().name("mg-update-check".into()).spawn(move||{let r=updater::check_latest(CURRENT_TAG);let _=tx.send(r);wake.request_repaint();}){Ok(_)=>Self::Checking(rx),Err(_)=>Self::message("Проверка не удалась","Не удалось запустить проверку обновления.".into(),true)}}
 pub fn message(title:&'static str,detail:String,official_page:bool)->Self{Self::Message{title,detail,official_page}}
 pub fn download(release:updater::UpdateRelease,ctx:&Context)->Self{let exe=match std::env::current_exe(){Ok(p)=>p,Err(_)=>return Self::message("Установка не удалась","Не удалось определить файл запущенной программы.".into(),true)};let(tx,rx)=mpsc::channel();let wake=ctx.clone();match std::thread::Builder::new().name("mg-update-download".into()).spawn(move||{let r=updater::download_and_stage(&release,&exe);if let Err(mpsc::SendError(Ok(staged)))=tx.send(r){updater::discard_stage(staged);}wake.request_repaint();}){Ok(_)=>Self::Downloading(rx),Err(_)=>Self::message("Загрузка не удалась","Не удалось запустить загрузку обновления.".into(),true)}}
 pub fn poll(&mut self,ctx:&Context){let next=match self{
  Self::Checking(rx)=>match rx.try_recv(){Ok(Ok(updater::CheckOutcome::Available(r)))=>Some(Self::Available(r)),Ok(Ok(updater::CheckOutcome::Current))=>Some(Self::Current),Ok(Ok(updater::CheckOutcome::NotFound))=>Some(Self::NotFound),Ok(Err(e))=>Some(Self::message("Проверка не удалась",e,true)),Err(TryRecvError::Disconnected)=>Some(Self::message("Проверка не удалась","Фоновая проверка завершилась неожиданно.".into(),true)),Err(TryRecvError::Empty)=>{ctx.request_repaint_after(std::time::Duration::from_millis(125));None}},
  Self::Downloading(rx)=>match rx.try_recv(){Ok(Ok(r))=>Some(Self::Ready(r)),Ok(Err(e))=>Some(Self::message("Загрузка не удалась",e,true)),Err(TryRecvError::Disconnected)=>Some(Self::message("Загрузка не удалась","Фоновая загрузка завершилась неожиданно.".into(),true)),Err(TryRecvError::Empty)=>{ctx.request_repaint_after(std::time::Duration::from_millis(125));None}},_=>None};if let Some(next)=next{*self=next;}}
 pub fn inline_view(&self)->crate::about::InlineUpdate<'_>{use crate::about::InlineUpdate as V;match self{
  Self::Idle|Self::Ready(_)=>V::Idle,Self::Checking(_)=>V::Checking,Self::Available(r)=>V::Available{version:&r.tag},Self::Downloading(_)=>V::Downloading,Self::Current=>V::Current,Self::NotFound=>V::NotFound,Self::Message{detail,..}=>V::Error{detail}
 }}
 /// Only a verified, staged update needs a separate restart/save prompt.
 pub fn show(&self,ctx:&Context,needs_save:bool)->update_dialog::Action{match self{
  Self::Ready(s)=>{let version=s.version.tag();update_dialog::show(ctx,update_dialog::View::Ready{version:&version,needs_save}).action},_=>update_dialog::Action::None
 }}
 pub fn cancel(&mut self){if let Self::Ready(staged)=std::mem::take(self){updater::discard_stage(staged);}}
}

#[cfg(test)]
mod tests{
 use super::*;
 use crate::about::InlineUpdate;
 #[test]
 fn explicit_check_results_distinguish_current_not_found_and_errors(){
  let ctx=Context::default();
  for (result,expected) in [
   (Ok(updater::CheckOutcome::Current),"current"),
   (Ok(updater::CheckOutcome::NotFound),"notfound"),
   (Err("GitHub недоступен (HTTP 403)".into()),"error"),
   (Err("Не удалось подключиться к GitHub по HTTPS".into()),"error")
  ]{
   let(tx,rx)=mpsc::channel();let mut state=State::Checking(rx);
   assert!(matches!(state.inline_view(),InlineUpdate::Checking));
   tx.send(result).expect("send inert outcome");state.poll(&ctx);
   match (expected,state.inline_view()){
    ("current",InlineUpdate::Current)|("notfound",InlineUpdate::NotFound)=>{},
    ("error",InlineUpdate::Error{detail})=>assert!(!detail.is_empty()),
    _=>panic!("incorrect inline outcome"),
   };
   assert_eq!(state.show(&ctx,false),update_dialog::Action::None,"check/result must not open modal");
   state.cancel();assert!(matches!(state.inline_view(),InlineUpdate::Idle));
  }
 }
 #[test]
 fn closing_pending_check_drops_receiver_and_prevents_stale_result(){
  let ctx=Context::default();let(tx,rx)=mpsc::channel();let mut state=State::Checking(rx);
  state.poll(&ctx);assert!(matches!(state.inline_view(),InlineUpdate::Checking));
  state.cancel();assert!(!state.active());
  assert!(tx.send(Ok(updater::CheckOutcome::Current)).is_err());
  assert!(matches!(state.inline_view(),InlineUpdate::Idle));
 }
}
