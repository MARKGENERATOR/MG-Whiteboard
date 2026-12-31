//! Active project location and save/save-as semantics, independent of the
//! native dialog. Only successful writes/opens change the remembered path.
use std::path::{Path,PathBuf};
use crate::model::{Project,save_project,load_project};
#[derive(Default)]pub struct ProjectFile{active:Option<PathBuf>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum SaveMode{Current,As}
pub fn shortcut(shift:bool)->SaveMode{if shift{SaveMode::As}else{SaveMode::Current}}
impl ProjectFile{
 pub fn path(&self)->Option<&Path>{self.active.as_deref()}
 pub fn save(&mut self,project:&Project,mode:SaveMode,choose:impl FnOnce(Option<&Path>)->Option<PathBuf>)->Result<bool,Box<dyn std::error::Error>>{
  let target=match (mode,self.active.as_ref()){(SaveMode::Current,Some(path))=>Some(path.clone()),_=>choose(self.path())};
  let Some(target)=target else{return Ok(false)};save_project(&target,project)?;self.active=Some(target);Ok(true)
 }
 pub fn open(&mut self,path:&Path)->Result<Project,Box<dyn std::error::Error>>{let project=load_project(path)?;self.active=Some(path.to_owned());Ok(project)}
}
#[cfg(test)]mod tests{use super::*;use crate::model::{Item,P};
 #[test]fn save_as_and_cancel_and_current_overwrite_only_active_file(){let root=std::env::temp_dir().join(format!("mg-file-state-{}",std::process::id()));let _=std::fs::remove_dir_all(&root);std::fs::create_dir(&root).unwrap();let a=root.join("original.mgwb");let b=root.join("copy.mgwb");let mut state=ProjectFile::default();let mut p=Project::default();assert!(!state.save(&p,SaveMode::Current,|old|{assert!(old.is_none());None}).unwrap());assert!(state.path().is_none());assert!(state.save(&p,SaveMode::Current,|_|Some(a.clone())).unwrap());let original=std::fs::read(&a).unwrap();p.items.push(Item{points:vec![P::new(1.,2.),P::new(10.,12.)],..Default::default()});assert!(!state.save(&p,SaveMode::As,|old|{assert_eq!(old,Some(a.as_path()));None}).unwrap());assert_eq!(std::fs::read(&a).unwrap(),original);assert!(state.save(&p,SaveMode::As,|_|Some(b.clone())).unwrap());assert_eq!(state.path(),Some(b.as_path()));assert_eq!(std::fs::read(&a).unwrap(),original);assert_eq!(load_project(&b).unwrap().items.len(),1);p.items.clear();assert!(state.save(&p,SaveMode::Current,|_|panic!("known project must not open dialog")).unwrap());assert!(load_project(&b).unwrap().items.is_empty());assert_eq!(std::fs::read(&a).unwrap(),original);assert!(state.open(&root.join("missing.mgwb")).is_err());assert_eq!(state.path(),Some(b.as_path()));assert!(state.save(&p,SaveMode::As,|_|Some(root.join("absent").join("x.mgwb"))).is_err());assert_eq!(state.path(),Some(b.as_path()));assert!(state.open(&a).is_ok());assert_eq!(state.path(),Some(a.as_path()));assert_eq!(shortcut(true),SaveMode::As);assert_eq!(shortcut(false),SaveMode::Current);assert_eq!(std::fs::read_dir(&root).unwrap().count(),2);std::fs::remove_dir_all(root).unwrap();}
 #[test]fn failed_atomic_replacement_cleans_temp_and_keeps_destination(){let root=std::env::temp_dir().join(format!("mg-file-atomic-{}",std::process::id()));let _=std::fs::remove_dir_all(&root);std::fs::create_dir(&root).unwrap();let directory=root.join("target.mgwb");std::fs::create_dir(&directory).unwrap();let sentinel=directory.join("untouched");std::fs::write(&sentinel,b"original").unwrap();assert!(save_project(&directory,&Project::default()).is_err());assert_eq!(std::fs::read(&sentinel).unwrap(),b"original");assert_eq!(std::fs::read_dir(&root).unwrap().count(),1);std::fs::remove_dir_all(root).unwrap();}

}
