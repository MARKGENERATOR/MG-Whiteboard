#![cfg_attr(target_os="windows",windows_subsystem="windows")]
mod model;mod clipboard_image;mod project_file;mod render;mod export;mod gpu;mod ui;mod zoom;mod native_window;mod color_dialog;mod text_panel;mod inline_text;mod clear_dialog;mod about;mod about_logo;mod updater;mod manual_update;mod update_dialog;mod radio;mod radio_panel;mod chrome;mod print_board;mod print_dialog;mod lc_calculator;
use model::*;use render::Renderer;use export::{Export,FORMATS,JPG_FORMAT,PDF_FORMAT,PRESETS,SHEETS,ORIENT,DPI_VALUES,DPI_LABELS};use ui::*;
use eframe::egui::{self as e,*};
const MARKERS:[&str;5]=["#151b2a","#377fe9","#ef4144","#1bbb58","#ffce16"];
const TEXT_COLORS:[&str;6]=["#151b2a","#ea4638","#e99b09","#46a5df","#0d9976","#c768a3"];
const STYLES:[&str;3]=["Сплошная","Пунктир","Точки"];
const TOOLS:[(&str,&str);19]=[("Select","Выбор"),("Pen","Маркер"),("Hand","Рука"),("Erase","Ластик"),("Fill","Заливка"),("Text","Текст"),("Image","Вставить изображение"),("Rectangle","Прямоугольник"),("Square","Квадрат"),("Ellipse","Эллипс"),("Circle","Круг"),("Triangle","Треугольник"),("Diamond","Ромб"),("Sectors","Круг с фазами"),("Line","Линия"),("LineHorizontal","Горизонтальная линия"),("LineVertical","Вертикальная линия"),("Arrow","Стрелка"),("Lock",LOCK_TOOLTIP)];
enum Gesture{Pan{start:Pos2,offset:P},Draw{start:P},Erase{last:P},SelectRect{start:P,end:P},Move{start:P,original:Vec<Item>},Resize{corner:usize,from:B,original:Vec<Item>},TextGrab{start:P,screen:Pos2,resize:Option<(usize,B)>}}
struct Whiteboard{
 project:Project,project_file:project_file::ProjectFile,tool:String,color:Color32,marker_idx:usize,custom_color:Color32,pen_width:f32,erase_width:f32,style:usize,proportions:bool,sectors:u32,text_color:Color32,text_custom:Color32,text_font:String,text_size:f32,bold:bool,italic:bool,underline:bool,font_names:Vec<String>,
 renderer:Renderer,gpu:gpu::GpuCanvas,selected:Vec<usize>,clipboard:Vec<Item>,clipboard_sequence:Option<u32>,undo:Vec<Vec<Item>>,redo:Vec<Vec<Item>>,gesture:Option<Gesture>,draft:Option<Item>,edit:Option<usize>,text_placing:Option<usize>,edit_focused:bool,edit_original:Option<Item>,edit_click:Option<P>,inline_rect:Option<Rect>,board_rect:Rect,
 about:bool,lc_open:bool,lc_calc:lc_calculator::LcCalculator,update_state:manual_update::State,file_menu:bool,print_requested:bool,print_dialog:Option<print_dialog::PrintDialog>,file_button:Rect,color_picker:Option<bool>,color_dialog:Option<color_dialog::ColorDialog>,clear_confirm:bool,export:Option<Export>,export_pending:Option<(Export,std::time::Instant)>,export_job:Option<std::sync::mpsc::Receiver<(u64,Export,Result<Vec<u8>,String>)>>,export_cache:Option<(Export,Result<Vec<u8>,String>)>,export_generation:u64,dark:bool,error:Option<String>,fullscreen:native_window::FullscreenController,radio:radio::RadioPlayer,radio_logo:radio_panel::RadioLogo,brand_logo:chrome::BrandLogo,logo:TextureHandle,logo_px:u32,logo_dark:bool,startup_at:std::time::Instant,startup_attempt:u8,zoom_entry:String,zoom_entry_editing:bool,zoom_entry_dirty:bool,wheel_zoom:zoom::WheelZoom
}
fn editor_family()->FontFamily{FontFamily::Name("whiteboard-text".into())}
fn font_definitions(selected:Option<(Vec<u8>,u32)>,bold:bool,italic:bool,about_black:Option<(Vec<u8>,u32)>)->FontDefinitions{
 let mut defs=FontDefinitions::default();about::add_fonts(&mut defs,about_black);add_bottom_fonts(&mut defs);defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(render::FALLBACK_FONT));
 for family in [FontFamily::Proportional,FontFamily::Monospace]{defs.families.entry(family).or_default().push("embedded-cyrillic".into());}
 defs.font_data.insert("embedded-styled".into(),FontData::from_static(render::fallback_font(bold,italic)));
 let mut fonts=vec!["embedded-styled".into()];if let Some((bytes,index))=selected{let mut font=FontData::from_owned(bytes);font.index=index;defs.font_data.insert("selected-board-font".into(),font);fonts.insert(0,"selected-board-font".into());}
 defs.families.insert(editor_family(),fonts);defs
}
fn install_ui_fonts(ctx:&Context,about_black:Option<(Vec<u8>,u32)>){ctx.set_fonts(font_definitions(None,false,false,about_black));}
fn c(s:&str)->Color32{let p=parse_color(s);Color32::from_rgb(p[0],p[1],p[2])}
fn cs(v:Color32)->String{color_string(v.to_array())}


impl Whiteboard{
 fn new(cc:&eframe::CreationContext<'_>)->Self{
  init_style(&cc.egui_ctx);let renderer=Renderer::new();let font_names=renderer.font_names();
  let about_black=font_names.iter().find(|name|name.eq_ignore_ascii_case("Arial Black")).map(|name|renderer.font_data(name,true,false));
  install_ui_fonts(&cc.egui_ctx,about_black);let logo_px=about::logo_pixels(cc.egui_ctx.pixels_per_point());let logo=about_logo::render_logo(&cc.egui_ctx,logo_px,false);
  let text_font=if font_names.contains(&"Segoe UI".to_string()){"Segoe UI".into()}else{font_names.first().cloned().unwrap_or("Segoe UI".into())};
  Self{project:Project::default(),project_file:project_file::ProjectFile::default(),tool:"Select".into(),color:c(MARKERS[0]),marker_idx:0,custom_color:c("#8459db"),pen_width:6.,erase_width:36.,style:0,proportions:true,sectors:8,text_color:c(TEXT_COLORS[0]),text_custom:c("#8459db"),text_font,text_size:28.,bold:false,italic:false,underline:false,font_names,renderer,gpu:gpu::GpuCanvas::new(),selected:vec![],clipboard:vec![],clipboard_sequence:None,undo:vec![],redo:vec![],gesture:None,draft:None,edit:None,text_placing:None,edit_focused:false,edit_original:None,edit_click:None,inline_rect:None,board_rect:Rect::NOTHING,about:false,lc_open:false,lc_calc:lc_calculator::LcCalculator::default(),update_state:manual_update::State::default(),file_menu:false,print_requested:false,print_dialog:None,file_button:Rect::NOTHING,color_picker:None,color_dialog:None,clear_confirm:false,export:None,export_pending:None,export_job:None,export_cache:None,export_generation:0,dark:false,error:None,fullscreen:native_window::FullscreenController::default(),radio:radio::RadioPlayer::new(),radio_logo:radio_panel::RadioLogo::new(&cc.egui_ctx),brand_logo:chrome::BrandLogo::new(&cc.egui_ctx),logo,logo_px,logo_dark:false,startup_at:std::time::Instant::now(),startup_attempt:0,zoom_entry:"100%".into(),zoom_entry_editing:false,zoom_entry_dirty:false,wheel_zoom:zoom::WheelZoom::default()}
 }
 fn straighten_selection(&mut self){if let Some(items)=model::straighten_selected(&self.project.items,&self.selected){self.checkpoint();self.project.items=items;}}
 fn checkpoint(&mut self){self.undo.push(self.project.items.clone());if self.undo.len()>64{self.undo.remove(0);}self.redo.clear()}
 fn undo(&mut self){if let Some(v)=self.undo.pop(){self.redo.push(std::mem::replace(&mut self.project.items,v));self.selected.clear();self.edit=None;self.text_placing=None}}
 fn redo(&mut self){if let Some(v)=self.redo.pop(){self.undo.push(std::mem::replace(&mut self.project.items,v));self.selected.clear();self.edit=None;self.text_placing=None}}
 fn delete(&mut self){if self.selected.is_empty(){return}self.checkpoint();for n in self.selected.iter().rev(){if *n<self.project.items.len(){self.project.items.remove(*n);}}self.selected.clear();self.edit=None;self.text_placing=None;}
 fn copy(&mut self){let items:Vec<_>=self.selected.iter().filter_map(|i|self.project.items.get(*i).cloned()).collect();if !items.is_empty(){self.clipboard=items;self.clipboard_sequence=clipboard_image::sequence();}}
 fn paste(&mut self,p:P){if self.clipboard.is_empty(){return}self.text_placing=None;self.checkpoint();let b=bounds(&self.clipboard).unwrap_or_default();let d=p.sub(P::new(b.l,b.t));self.selected.clear();for mut i in self.clipboard.clone(){i.translate(d);self.selected.push(self.project.items.len());self.project.items.push(i);}}
 fn switch(&mut self,t:&str){self.finish_edit(false);self.text_placing=None;if t=="Lock"{self.proportions=!self.proportions;}else if t=="Image"{self.import_image();self.tool="Select".into()}else{self.tool=t.into();if t!="Select"{self.selected.clear();}if t=="Fill"{self.color_picker=Some(false);}}}
 fn world(&self,p:Pos2)->P{P::new((p.x-self.board_rect.min.x-self.project.offset.x)/self.project.zoom,(p.y-self.board_rect.min.y-self.project.offset.y)/self.project.zoom)}
 fn screen(&self,p:P)->Pos2{pos2(self.board_rect.min.x+self.project.offset.x+p.x*self.project.zoom,self.board_rect.min.y+self.project.offset.y+p.y*self.project.zoom)}
 fn zoom_at(&mut self,p:Pos2,z:f32){let z=z.clamp(0.1,10.);let anchor=P::new(p.x-self.board_rect.min.x,p.y-self.board_rect.min.y);self.project.offset=zoom::anchored_offset(self.project.offset,anchor,self.project.zoom,z);self.project.zoom=z;self.sync_zoom_entry();}
 fn sync_zoom_entry(&mut self){let p=self.project.zoom*100.;self.zoom_entry=format!("{:.0}%",p);}
 fn step_zoom(&mut self,ctx:&Context,direction:i32,step:u32,anchor:Pos2){let time=ctx.input(|i|i.time);self.wheel_zoom.step(time,self.project.zoom*100.,direction,step,P::new(anchor.x,anchor.y));ctx.request_repaint();}
 fn commit_zoom_entry(&mut self){if let Some(p)=zoom::parse_percent(&self.zoom_entry){self.zoom_at(self.board_rect.center(),p/100.);}else{self.sync_zoom_entry();}self.wheel_zoom.reset();}
 fn wheel_zoom_at(&mut self,ctx:&Context,anchor:Pos2){
  let(time,notches)=ctx.input(|i|(i.time,i.events.iter().filter_map(|event|if let Event::MouseWheel{unit,delta,..}=event{let n=match unit{MouseWheelUnit::Line=>delta.y,MouseWheelUnit::Point=>delta.y/40.,MouseWheelUnit::Page=>delta.y*3.};Some(n.clamp(-4.,4.))}else{None}).sum::<f32>()));
  if notches.abs()>0.001&&self.gesture.is_none()&&!self.zoom_entry_editing{self.wheel_zoom.wheel(time,self.project.zoom*100.,notches,P::new(anchor.x,anchor.y));ctx.request_repaint();}
 }
 fn settle_zoom(&mut self,ctx:&Context){
  let time=ctx.input(|i|i.time);if let Some((percent,anchor))=self.wheel_zoom.sample(time){self.zoom_at(pos2(anchor.x,anchor.y),percent/100.);}
  if self.wheel_zoom.pending(){ctx.request_repaint();}
 }
 fn selected_bounds(&self)->Option<B>{self.selected.iter().filter_map(|i|self.project.items.get(*i).map(Item::bounds)).reduce(B::union)}
 fn corners(b:B)->[P;4]{[P::new(b.l,b.t),P::new(b.r,b.t),P::new(b.r,b.b),P::new(b.l,b.b)]}
 fn text_style(item:&mut Item,font:String,size:f32,color:Color32,bold:bool,italic:bool,underline:bool){item.font=font;item.size=size;item.color=cs(color);item.bold=bold;item.italic=italic;item.underline=underline;}
 fn update_text_metrics(&mut self,n:usize){if let Some(i)=self.project.items.get(n){if i.kind=="Text"{let (w,h)=self.renderer.text_metrics(i);self.project.items[n].w=w;self.project.items[n].h=h;}}}
 fn sync_text_controls(&mut self,n:usize){if let Some(i)=self.project.items.get(n){if i.kind=="Text"{self.text_font=i.font.clone();self.text_size=i.size;self.text_color=c(&i.color);self.bold=i.bold;self.italic=i.italic;self.underline=i.underline;}}}
 fn apply_text_style(&mut self){if let Some(n)=self.edit.or_else(||if self.selected.len()==1{self.selected.first().copied()}else{None}){if self.project.items.get(n).is_some_and(|i|i.kind=="Text"){if self.edit.is_none(){self.checkpoint();}Self::text_style(&mut self.project.items[n],self.text_font.clone(),self.text_size,self.text_color,self.bold,self.italic,self.underline);self.update_text_metrics(n);}}if self.edit.is_some(){self.edit_focused=false;}}
 fn finish_edit(&mut self,cancel:bool){if let Some(n)=self.edit.take(){if cancel{if let Some(original)=self.edit_original.take(){if n<self.project.items.len(){self.project.items[n]=original;}}else if n<self.project.items.len(){self.project.items.remove(n);self.selected.clear();}}else if self.project.items.get(n).is_some_and(|i|i.text.trim().is_empty()){self.project.items.remove(n);self.selected.clear();}else{self.update_text_metrics(n);}}self.edit_original=None;self.edit_click=None;self.inline_rect=None;self.edit_focused=false;}
 fn commit_text_selection(&mut self)->bool{let n=self.edit;self.finish_edit(false);if let Some(n)=n{if self.project.items.get(n).is_some_and(|i|i.kind=="Text"&&!i.text.trim().is_empty())&&self.selected.contains(&n){self.tool="Text".into();self.text_placing=Some(n);self.selected=vec![n];self.sync_text_controls(n);return true}}false}
 fn enter_text(&mut self,w:P){self.text_placing=None;self.finish_edit(false);self.checkpoint();if let Some(n)=self.project.items.iter().rposition(|i|i.kind=="Text"&&i.hit(w,4./self.project.zoom)){self.selected=vec![n];let i=&self.project.items[n];self.edit_original=Some(i.clone());self.text_font=i.font.clone();self.text_size=i.size;self.text_color=c(&i.color);self.bold=i.bold;self.italic=i.italic;self.underline=i.underline;self.edit=Some(n);}else{let mut i=Item{kind:"Text".into(),x:w.x,y:w.y,..Default::default()};Self::text_style(&mut i,self.text_font.clone(),self.text_size,self.text_color,self.bold,self.italic,self.underline);self.project.items.push(i);let n=self.project.items.len()-1;self.selected=vec![n];self.edit=Some(n);self.edit_original=None;}self.edit_click=Some(w);self.edit_focused=false;}

 fn text_edge_index(&self,w:P)->Option<usize>{self.project.items.iter().rposition(|i|text_edge_hit(i,w,self.project.zoom))}
 fn start_text_move(&mut self,w:P)->bool{let Some(mut n)=self.text_edge_index(w)else{return false};if self.edit!=Some(n){self.finish_edit(false);let Some(updated)=self.text_edge_index(w)else{return false};n=updated;}self.checkpoint();self.selected=vec![n];self.sync_text_controls(n);self.gesture=Some(Gesture::Move{start:w,original:self.project.items.clone()});true}
 fn start(&mut self,screen:Pos2,pan:bool,shift:bool){
  self.wheel_zoom.reset();let w=self.world(screen);if pan||self.tool=="Hand"{self.gesture=Some(Gesture::Pan{start:screen,offset:self.project.offset});return}
  if self.tool=="Text"&&near_text_commit_hit(&self.project.items,self.edit,w,self.project.zoom)&&self.commit_text_selection(){self.gesture=Some(Gesture::TextGrab{start:w,screen,resize:None});return}
  if self.tool=="Text"{if let Some(n)=self.text_placing{if let Some(item)=self.project.items.get(n){match text_placement_press(item,w,self.project.zoom){TextPlacementPress::Move=>{self.gesture=Some(Gesture::TextGrab{start:w,screen,resize:None});return},TextPlacementPress::Resize(k)=>{self.gesture=Some(Gesture::TextGrab{start:w,screen,resize:Some((k,item.bounds()))});return},TextPlacementPress::Dismiss=>{self.text_placing=None;self.selected.clear();return}}}else{self.text_placing=None;self.selected.clear();return}}}
  match self.tool.as_str(){
   "Select"=>{self.finish_edit(false);if let Some(b)=self.selected_bounds(){for (k,p) in Self::corners(b).iter().enumerate(){if self.screen(*p).distance(screen)<10.{self.checkpoint();self.gesture=Some(Gesture::Resize{corner:k,from:b,original:self.project.items.clone()});return}}if !shift&&b.contains(w){self.checkpoint();self.gesture=Some(Gesture::Move{start:w,original:self.project.items.clone()});return}}
    let hit=self.project.items.iter().rposition(|o|o.hit(w,5./self.project.zoom));if let Some(n)=hit{if shift{if self.selected.contains(&n){self.selected.retain(|x|*x!=n)}else{self.selected.push(n);self.selected.sort_unstable();}}else if !self.selected.contains(&n){self.selected=vec![n]}if self.selected.len()==1{self.sync_text_controls(self.selected[0]);}if !self.selected.is_empty(){self.checkpoint();self.gesture=Some(Gesture::Move{start:w,original:self.project.items.clone()});}}else{if !shift{self.selected.clear()}self.gesture=Some(Gesture::SelectRect{start:w,end:w})}},
   "Erase"=>{self.checkpoint();self.gesture=Some(Gesture::Erase{last:w});self.erase_at(w,w)},
   "Fill"=>{if let Some(n)=self.project.items.iter().rposition(|i|i.contains_fill(w)){self.checkpoint();self.project.items[n].fill_color=Some(cs(self.color));}},
   "Text"=>{if !self.start_text_move(w){self.enter_text(w)}},
   _=>{let mut i=Item{kind:if self.tool=="LineHorizontal"||self.tool=="LineVertical"{"Line".into()}else{self.tool.clone()},color:cs(self.color),style:STYLES[self.style].into(),width:self.pen_width,smooth_radius:7./self.project.zoom,x:w.x,y:w.y,sectors:self.sectors,..Default::default()};if i.kind=="Pen"{i.points.push(w)}self.draft=Some(i);self.gesture=Some(Gesture::Draw{start:w});}
  }
 }
 fn erase_at(&mut self,a:P,b:P){let bounds=B::new(a,b).grow(self.erase_width/2.);for item in &mut self.project.items{if item.bounds().intersects(bounds){if let Some(e)=item.erasures.last_mut(){if e.width==self.erase_width&&e.points.last().is_some_and(|p|*p==a){e.points.push(b);continue}}item.erasures.push(Erasure{width:self.erase_width,points:vec![a,b]});}}}
 fn drag(&mut self,screen:Pos2){let w=self.world(screen);let Some(g)=self.gesture.take()else{return};let g=match g{
  Gesture::Pan{start,offset}=>{self.project.offset=offset.add(P::new(screen.x-start.x,screen.y-start.y));Gesture::Pan{start,offset}},
  Gesture::Draw{start}=>{if let Some(i)=&mut self.draft{let d=w.sub(start);if i.kind=="Pen"{if i.points.last().is_none_or(|p|p.sub(w).len()>0.5/self.project.zoom){i.points.push(w)}}else{let v=creation_delta(&self.tool,d,self.proportions);i.w=v.x;i.h=v.y;}}Gesture::Draw{start}},
  Gesture::Erase{last}=>{if last.sub(w).len()>0.2/self.project.zoom{self.erase_at(last,w)}Gesture::Erase{last:w}},
  Gesture::SelectRect{start,..}=>Gesture::SelectRect{start,end:w},
  Gesture::TextGrab{start,screen:at,resize}=>{if text_grab_drag_started(P::new(at.x,at.y),P::new(screen.x,screen.y)){self.checkpoint();let original=self.project.items.clone();if let Some((corner,from))=resize{self.gesture=Some(Gesture::Resize{corner,from,original});self.drag(screen);return}let d=w.sub(start);for n in &self.selected{if let Some(old)=original.get(*n){let mut i=old.clone();i.translate(d);self.project.items[*n]=i}}Gesture::Move{start,original}}else{Gesture::TextGrab{start,screen:at,resize}}},
  Gesture::Move{start,original}=>{let d=w.sub(start);for n in &self.selected{if let Some(old)=original.get(*n){let mut i=old.clone();i.translate(d);self.project.items[*n]=i}}Gesture::Move{start,original}},
  Gesture::Resize{corner,from,original}=>{let corners=Self::corners(from);let anchor=corners[(corner+2)%4];let mut target=w;let keep=self.proportions||self.selected.iter().any(|j|original.get(*j).is_some_and(|i|i.kind=="Image"));if keep{let sx=(target.x-anchor.x).abs()/from.w().max(1.);let sy=(target.y-anchor.y).abs()/from.h().max(1.);let s=sx.max(sy).max(0.005);target.x=anchor.x+(from.w()*s).copysign(target.x-anchor.x);target.y=anchor.y+(from.h()*s).copysign(target.y-anchor.y);}let to=B::new(anchor,target);if to.w()>0.1&&to.h()>0.1{for n in &self.selected{if let Some(old)=original.get(*n){let mut i=old.clone();i.resize(from,to);self.project.items[*n]=i}}}Gesture::Resize{corner,from,original}}
 };self.gesture=Some(g);}
 fn finish(&mut self){match self.gesture.take(){Some(Gesture::Draw{..})=>{if let Some(i)=self.draft.take(){if i.kind=="Pen"||i.w.abs()+i.h.abs()>1.{self.checkpoint();self.project.items.push(i);}}},Some(Gesture::SelectRect{start,end})=>{let b=B::new(start,end);for (n,i) in self.project.items.iter().enumerate(){let q=i.bounds();if b.contains(P::new(q.l,q.t))&&b.contains(P::new(q.r,q.b))&&!self.selected.contains(&n){self.selected.push(n)}}self.selected.sort_unstable();self.selected.dedup();},Some(Gesture::Move{..})|Some(Gesture::Resize{..})=>{if self.edit.is_some(){self.edit_focused=false;}if self.text_placing.take().is_some(){self.selected.clear();}},_=>{}}}
 fn add_image(&mut self,bytes:Vec<u8>,width:u32,height:u32,point:Pos2){
  let (w,h)=(width as f32,height as f32);if w<=0.||h<=0.{return}
  let size=(400./w.max(h)).min(1.)/self.project.zoom;let (w,h)=(w*size,h*size);
  let mut p=self.world(point);p.x-=w/2.;p.y-=h/2.;
  self.text_placing=None;self.checkpoint();self.project.items.push(Item{kind:"Image".into(),image:Some(bytes),x:p.x,y:p.y,w,h,..Default::default()});
  self.selected=vec![self.project.items.len()-1];self.tool="Select".into();
 }
 fn paste_board(&mut self,point:Pos2){
  if clipboard_image::prefer_external(clipboard_image::sequence(),self.clipboard_sequence,!self.clipboard.is_empty()){
   match clipboard_image::read_image(){Ok(Some(image))=>{self.add_image(image.png,image.width,image.height,point);return},Ok(None)=>{},Err(error)=>{self.error=Some(error);return}}
  }
  self.paste(self.world(point));
 }
 fn import_image(&mut self){let Some(path)=rfd::FileDialog::new().add_filter("Изображения",&["jpg","jpeg","png","gif","bmp","webp","tif","tiff"]).pick_file()else{return};match std::fs::read(path).and_then(|v|image::load_from_memory(&v).map(|i|(v,i)).map_err(std::io::Error::other)){Ok((bytes,img))=>self.add_image(bytes,img.width(),img.height(),self.board_rect.center()),Err(e)=>self.error=Some(e.to_string())}}

 fn save(&mut self,mode:project_file::SaveMode){let _=self.save_checked(mode);}
 fn save_checked(&mut self,mode:project_file::SaveMode)->bool{self.file_menu=false;self.finish_edit(false);let result=self.project_file.save(&self.project,mode,|active|{
  let mut d=rfd::FileDialog::new().set_file_name(DEFAULT_PROJECT_FILENAME).add_filter("Проект MG Whiteboard",&["mgwb"]);
  if let Some(path)=active{if let Some(parent)=path.parent(){d=d.set_directory(parent);}if let Some(name)=path.file_name(){d=d.set_file_name(name.to_string_lossy());}}
  d.save_file()
 });match result{Ok(saved)=>saved,Err(e)=>{self.error=Some(e.to_string());false}}}
 fn open(&mut self){if let Some(path)=rfd::FileDialog::new().add_filter("Проект MG Whiteboard",&["mgwb"]).pick_file(){match self.project_file.open(&path){Ok(p)=>{self.project=p;for n in 0..self.project.items.len(){self.update_text_metrics(n);}self.undo.clear();self.redo.clear();self.selected.clear();self.edit=None;self.text_placing=None;self.sync_zoom_entry();self.wheel_zoom.reset();},Err(e)=>self.error=Some(e.to_string())}}}
 fn print_board(&mut self){self.file_menu=false;self.print_requested=true;}
 fn editing_modal(&self)->bool{self.update_state.active()||self.print_requested||self.print_dialog.is_some()}
 fn process_print(&mut self,ctx:&Context,frame:&eframe::Frame){
  if std::mem::take(&mut self.print_requested){self.finish_edit(false);self.about=false;self.wheel_zoom.reset();self.print_dialog=Some(print_dialog::PrintDialog::new(self.project.grid));}
  let print_grid_step=grid_step(self.project.zoom);
  let Some(dialog)=self.print_dialog.as_mut()else{return};
  let action=dialog.show(ctx,&mut self.renderer,&self.project.items,print_grid_step,self.dark);
  #[cfg(windows)]let owner={use raw_window_handle::{HasWindowHandle,RawWindowHandle};frame.window_handle().ok().and_then(|h|if let RawWindowHandle::Win32(w)=h.as_raw(){Some(w.hwnd.get())}else{None}).unwrap_or(0)};
  #[cfg(not(windows))]let owner={let _=frame;0};
  let result=match action{
    print_dialog::PrintAction::Pending=>return,
    print_dialog::PrintAction::Cancel=>{self.print_dialog=None;return;},
    print_dialog::PrintAction::Advanced(grid)=>print_board::print(&mut self.renderer,&self.project.items,grid,self.dark,owner),
    print_dialog::PrintAction::Submit(selection,grid)=>print_board::submit(&mut self.renderer,&self.project.items,grid,self.dark,owner,selection),
  };
  self.print_dialog=None;
  match result{Ok(print_board::PrintOutcome::Cancelled)=>{},Ok(print_board::PrintOutcome::Submitted{dpi,limited:true})=>self.error=Some(format!("Задание отправлено в очередь печати. Рисунок подготовлен с {dpi} DPI (предел 600 DPI / 48 Мп).")),Ok(print_board::PrintOutcome::Submitted{..})=>{},Err(e)=>self.error=Some(e)}
 }
 fn clear(&mut self){self.finish_edit(false);self.file_menu=false;if !self.project.items.is_empty(){self.clear_confirm=true;}}
 fn clear_popup(&mut self,ctx:&Context){if !self.clear_confirm{return}match clear_dialog::show_clear_dialog(ctx).action{clear_dialog::ClearAction::Pending=>{},clear_dialog::ClearAction::Cancel=>self.clear_confirm=false,clear_dialog::ClearAction::Clear=>{self.checkpoint();self.project.items.clear();self.selected.clear();self.edit=None;self.text_placing=None;self.clear_confirm=false;}}}

 fn keys(&mut self,ctx:&Context){let paste_requested=clipboard_image::take_shortcut(ctx);if self.about||self.editing_modal()||self.clear_confirm||self.color_picker.is_some()||(self.lc_open&&self.lc_calc.has_input_focus(ctx)){return}if ctx.memory(|m|m.any_popup_open()){if ctx.input(|i|i.key_pressed(Key::Escape)){ctx.memory_mut(|m|m.close_popup());}return}if let Some(mode)=ctx.input(|i|(self.export.is_none()&&!self.about&&self.error.is_none()&&i.modifiers.command&&i.key_pressed(Key::S)).then(||project_file::shortcut(i.modifiers.shift))){self.save(mode);return}if self.edit.is_some(){match inline_text::edit_command(ctx){inline_text::EditCommand::Cancel=>{self.finish_edit(true);return},inline_text::EditCommand::Commit=>{self.commit_text_selection();return},inline_text::EditCommand::Continue=>{return}}}if self.export.is_some(){if ctx.input(|i|i.key_pressed(Key::Escape))&&!ctx.wants_keyboard_input(){self.close_export();}return}if ctx.wants_keyboard_input(){return}if paste_requested{if self.about||self.file_menu||self.error.is_some()||(self.lc_open&&ctx.input(|i|i.pointer.hover_pos()).is_some_and(|p|self.lc_calc.panel_rect().is_some_and(|r|r.contains(p)))){return}let p=ctx.input(|i|i.pointer.hover_pos()).filter(|p|self.board_rect.contains(*p)).unwrap_or(self.board_rect.center());self.paste_board(p);return}if ctx.input(|i|i.key_pressed(Key::F11)){self.fullscreen.toggle(ctx);return}ctx.input(|i|{let cmd=i.modifiers.command;if cmd&&i.key_pressed(Key::Z){if i.modifiers.shift{self.redo()}else{self.undo()}}if cmd&&i.key_pressed(Key::Y){self.redo()}if cmd&&i.key_pressed(Key::C)||i.events.iter().any(|e|matches!(e,Event::Copy)){self.copy()}if cmd&&i.key_pressed(Key::X)||i.events.iter().any(|e|matches!(e,Event::Cut)){self.copy();self.delete()}if cmd&&i.key_pressed(Key::A){self.text_placing=None;self.selected=(0..self.project.items.len()).collect()}if cmd&&i.key_pressed(Key::O){self.open()}if cmd&&i.key_pressed(Key::P){self.file_menu=false;self.print_board()}if i.key_pressed(Key::Delete){self.delete()}if i.key_pressed(Key::Escape){self.finish_edit(false);self.selected.clear();self.text_placing=None;self.about=false;self.export=None;self.color_picker=None;self.file_menu=false;}})}
 fn play_njoy(&mut self){
  if self.radio.play("https://live.njoyradio.lv/02",Some("http://live.njoyradio.lv:8000/02")).is_err(){self.radio.stop();}
 }
 fn toolbar_top(&mut self,ctx:&Context){
  let metrics=chrome::metrics(ctx.screen_rect().width());
  let locked=self.editing_modal()||self.export.is_some()||self.clear_confirm||self.color_picker.is_some();
  TopBottomPanel::top("header").exact_height(64.).frame(Frame::none().fill(Color32::TRANSPARENT).stroke(Stroke::new(0.7_f32,palette(ctx).outline)).inner_margin(Margin::symmetric(15.,7.))).show(ctx,|ui|{
   chrome::paint_header_background(ui);
   ui.spacing_mut().item_spacing=vec2(metrics.spacing,4.);
   ui.horizontal_centered(|ui|{
    let brand_rect=chrome::brand(ui,&mut self.brand_logo,metrics);
    native_window::drag_region(ui,brand_rect);
    let left_end=ui.scope(|ui|{if locked{ui.disable();}ui.spacing_mut().item_spacing.x=0.;
      let r=chrome::tool_button(ui,"File","Файл",self.file_menu,true,metrics);self.file_button=r.rect;
      if r.clicked(){self.file_menu=!self.file_menu;self.about=false;}
      chrome::optical_separator(ui);
      if chrome::tool_button(ui,"Undo","Отменить (Ctrl+Z)",false,true,metrics).clicked(){self.undo();self.file_menu=false;}
      let redo=chrome::tool_button(ui,"Redo","Повторить (Ctrl+Y)",false,true,metrics);if redo.clicked(){self.redo();self.file_menu=false;}
      chrome::optical_separator(ui);
      let grid=chrome::tool_button(ui,"Grid","Сетка",self.project.grid,true,metrics);if grid.clicked(){self.project.grid=!self.project.grid;self.file_menu=false;}let eligible=!locked&&self.gesture.is_none()&&self.selected.iter().any(|&n|self.project.items.get(n).is_some_and(|i|i.kind=="Pen"&&i.points.len()>=2&&i.fill_color.is_none()));
      let straighten=chrome::tool_button(ui,"Straighten","Выпрямить линии",false,eligible,metrics);if eligible&&straighten.clicked(){self.straighten_selection();self.file_menu=false;}
      if chrome::tool_button(ui,"LC","Калькулятор LC",self.lc_open,true,metrics).clicked(){self.finish_edit(false);self.lc_open=!self.lc_open;self.file_menu=false;self.about=false;}
      let calculator=chrome::tool_button(ui,"Calculator","Калькулятор Windows",false,true,metrics);
      if calculator.clicked(){self.file_menu=false;if let Err(e)=open_windows_calculator(){self.error=Some(e);}}
      calculator.rect.right()
    }).inner;
    // Right-to-left allocation preserves the order: radio, theme, About,
    // minimize, maximize/restore and close, irrespective of window width.
    ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
      ui.spacing_mut().item_spacing.x=0.;
      let maximized=ctx.input(|i|i.viewport().maximized.unwrap_or(false));
      chrome::caption_button(ui,chrome::Caption::Close,metrics.caption,maximized);
      if self.fullscreen.active(){ui.add_enabled_ui(false,|ui|{chrome::caption_button(ui,chrome::Caption::Maximize,metrics.caption,maximized);});}else{chrome::caption_button(ui,chrome::Caption::Maximize,metrics.caption,maximized);}
      chrome::caption_button(ui,chrome::Caption::Minimize,metrics.caption,maximized);
      ui.add_enabled_ui(!locked,|ui|{
        if chrome::tool_button(ui,"Info","О программе",self.about,true,metrics).clicked(){self.about=!self.about;self.file_menu=false;}
        if chrome::tool_button(ui,if self.dark{"Sun"}else{"Moon"},if self.dark{"Светлая тема"}else{"Тёмная тема"},false,true,metrics).clicked(){
          self.dark=!self.dark;set_theme(ctx,self.dark);ctx.send_viewport_cmd(ViewportCommand::SetTheme(if self.dark{SystemTheme::Dark}else{SystemTheme::Light}));
        }
      });
      let status=self.radio.status();
      let phase=match status.phase{radio::RadioPhase::Stopped=>radio_panel::PanelPhase::Stopped,radio::RadioPhase::Buffering=>radio_panel::PanelPhase::Buffering,radio::RadioPhase::Playing=>radio_panel::PanelPhase::Playing,radio::RadioPhase::Paused=>radio_panel::PanelPhase::Paused,radio::RadioPhase::Error=>radio_panel::PanelPhase::Error};
      let state=radio_panel::PanelState{phase,title:status.title.as_deref(),error:status.error.as_deref(),volume:status.volume};
      chrome::radio_optical_space(ui);
      let player=radio_panel::show(ui,&state,&mut self.radio_logo); let actions=player.actions;
      if actions.play{self.play_njoy();ctx.request_repaint();}
      if actions.pause{self.radio.pause();ctx.request_repaint();}
      if actions.stop{self.radio.stop();ctx.request_repaint();}
      if let Some(volume)=actions.volume{self.radio.set_volume(volume);}
      if matches!(phase,radio_panel::PanelPhase::Playing|radio_panel::PanelPhase::Buffering){ctx.request_repaint_after(std::time::Duration::from_millis(180));}
      let free_left=left_end+metrics.spacing;let free_right=player.rect.left()-metrics.spacing;if free_right-free_left>8.{
        native_window::drag_region(ui,Rect::from_min_max(pos2(free_left,player.rect.top()),pos2(free_right,player.rect.bottom())));
      }
    });
   });
  });
 }
 fn file_popup(&mut self,ctx:&Context){
  if !self.file_menu{return}let mut action:Option<i32>=None;
  let area=Area::new(Id::new("file-popup")).order(Order::Foreground).fixed_pos(pos2(self.file_button.left(),69.)).movable(false).show(ctx,|ui|{card_for(ctx).inner_margin(Margin::same(8.)).show(ui,|ui|{ui.spacing_mut().item_spacing=vec2(0.,0.);ui.set_width(FILE_MENU_W);
    if menu_row(ui,"Открыть проект","Ctrl+O"){action=Some(-1)}if menu_row(ui,"Сохранить проект","Ctrl+S"){action=Some(-2)}if menu_row(ui,"Сохранить как","Ctrl+Shift+S"){action=Some(-5)}
    ui.separator();file_menu_heading(ui,"Экспорт рисунка");
    for(n,f)in FORMATS.iter().enumerate(){if menu_row(ui,&format!("Экспорт в {f}"),""){action=Some(n as i32)}}ui.separator();if menu_row(ui,"Печать","Ctrl+P"){action=Some(-4)}ui.separator();if menu_row(ui,"Очистить доску",""){action=Some(-3)}
  });});
  if let Some(a)=action{self.file_menu=false;match a{-1=>self.open(),-2=>self.save(project_file::SaveMode::Current),-5=>self.save(project_file::SaveMode::As),-3=>self.clear(),-4=>self.print_board(),n=>{self.finish_edit(false);self.export=Some(Export{fmt:n as usize,dark:self.dark,..Default::default()});self.export_pending=None;self.export_cache=None;self.export_generation=self.export_generation.wrapping_add(1);}}}
  else if ctx.input(|i|i.pointer.any_pressed()&&i.pointer.interact_pos().is_some_and(|p|!area.response.rect.contains(p)&&!self.file_button.contains(p))){self.file_menu=false;}
 }
 fn toolbar_left(&mut self,ctx:&Context){let (top,h)=left_layout_for(ctx.screen_rect().width(),ctx.screen_rect().height());Area::new(Id::new("left-tools")).order(Order::Foreground).fixed_pos(pos2(TOOL_PANEL_SIDE,top)).movable(false).show(ctx,|ui|{toolbar_card(ctx).show(ui,|ui|{if self.editing_modal()||self.export.is_some()||self.clear_confirm||self.color_picker.is_some(){ui.disable();}ui.spacing_mut().item_spacing=Vec2::ZERO;ui.set_width(TOOL_CONTENT_SIZE);for(kind,label)in TOOLS{let active=if kind=="Lock"{self.proportions}else{self.tool==kind};let response=icon_button(ui,kind,label,active,vec2(TOOL_CONTENT_SIZE,h));if kind=="Rectangle"{let r=response.rect;ui.painter().line_segment([pos2(r.left()+8.,r.top()),pos2(r.right()-8.,r.top())],Stroke::new(0.7_f32,palette(ctx).outline));}if response.clicked(){self.switch(kind)}}});});}
 fn toolbar_bottom(&mut self,ctx:&Context){
  let label_value=if self.tool=="Erase"{self.erase_width}else{self.pen_width};let bottom=bottom_layout_for(ctx,ctx.screen_rect().width(),label_value);Area::new(Id::new("bottom-tools")).order(Order::Foreground).fixed_pos(pencil_strip_position(ctx,bottom)).movable(false).show(ctx,|ui|{pencil_card(ctx,bottom).show(ui,|ui|{if self.editing_modal()||self.export.is_some()||self.clear_confirm||self.color_picker.is_some(){ui.disable();}ui.spacing_mut().item_spacing=vec2(3.,0.);ui.horizontal_centered(|ui|{
   for k in 0..6{ui.spacing_mut().item_spacing.x=if k<5{bottom.marker_spacing}else{3.};let col=if k<5{c(MARKERS[k])}else{self.custom_color};if marker(ui,col,k==5,self.marker_idx==k,bottom.marker).clicked(){self.marker_idx=k;if k==5{self.color_picker=Some(false)}else{self.color=col;}if self.tool!="Fill"{self.finish_edit(false);self.tool="Pen".into();self.text_placing=None;self.selected.clear();}}}
   bottom_marker_divider(ui,bottom);let erase=self.tool=="Erase";let val=if erase{&mut self.erase_width}else{&mut self.pen_width};bottom_width_label(ui,erase,label_value,bottom.label);slider(ui,val,if erase{120.}else{40.},bottom.slider);bottom_slider_divider(ui);
   bottom_style_combo(ui,&mut self.style,&STYLES,bottom.combo);
  });});});
  Area::new(Id::new("zoom-controls")).order(Order::Foreground).fixed_pos(zoom_strip_position(ctx,&self.zoom_entry,self.zoom_entry_editing)).movable(false).show(ctx,|ui|{zoom_card(ctx).show(ui,|ui|{if self.editing_modal()||self.export.is_some()||self.clear_confirm||self.color_picker.is_some(){ui.disable();}ui.spacing_mut().item_spacing=vec2(zoom_item_spacing(ctx),0.);ui.horizontal_centered(|ui|{if zoom_icon_button(ui,"ZoomOut","Уменьшить на 5%",false).clicked(){self.step_zoom(ctx,-1,5,self.board_rect.center());}
    let field=zoom_text_edit(ui,&mut self.zoom_entry,self.zoom_entry_editing).on_hover_text("Введи масштаб от 10 до 1000% и нажми Enter");
    let enter=ui.input(|i|i.key_pressed(Key::Enter));let esc=ui.input(|i|i.key_pressed(Key::Escape));if field.gained_focus(){self.zoom_entry_editing=true;self.zoom_entry_dirty=false;self.wheel_zoom.reset();}if field.changed(){self.zoom_entry_dirty=true;}if field.has_focus()&&esc{self.zoom_entry_editing=false;self.zoom_entry_dirty=false;self.sync_zoom_entry();self.wheel_zoom.reset();field.surrender_focus();}else if field.lost_focus()||field.has_focus()&&enter{self.zoom_entry_editing=false;if self.zoom_entry_dirty||enter{self.commit_zoom_entry();}else{self.sync_zoom_entry();}self.zoom_entry_dirty=false;if enter{field.surrender_focus();}}
    if zoom_icon_button(ui,"ZoomIn","Увеличить на 5%",false).clicked(){self.step_zoom(ctx,1,5,self.board_rect.center());}if zoom_icon_button(ui,"ZoomReset","Масштаб 100%",false).clicked(){let a=self.board_rect.center();self.wheel_zoom.reset_to_100(ctx.input(|i|i.time),self.project.zoom*100.,P::new(a.x,a.y));ctx.request_repaint();}if zoom_icon_button(ui,"Full","Полноэкранный режим (F11)",self.fullscreen.selected()).clicked(){self.fullscreen.toggle(ctx);}});});});
 }
 fn text_toolbar(&mut self,ctx:&Context){let selected_text=self.tool=="Select"&&self.selected.len()==1&&self.project.items.get(self.selected[0]).is_some_and(|i|i.kind=="Text");if self.tool!="Text"&&!selected_text{return}let disabled=self.editing_modal()||self.export.is_some()||self.clear_confirm||self.color_picker.is_some();let a=text_panel::format_panel(ctx,&mut self.text_font,&mut self.text_size,&mut self.text_color,&mut self.bold,&mut self.italic,&mut self.underline,&self.font_names,self.text_custom,disabled);if a.changed{self.apply_text_style()}if a.color_pick{self.color_picker=Some(true)}if a.delete{self.delete()}if a.undo{self.undo()}if a.redo{self.redo()}}
 fn sector_toolbar(&mut self,ctx:&Context){if self.tool!="Sectors"{return}Area::new(Id::new("sectors-toolbar")).order(Order::Foreground).anchor(Align2::CENTER_TOP,vec2(0.,74.)).show(ctx,|ui|{card_for(ctx).show(ui,|ui|{ui.horizontal_centered(|ui|{if self.editing_modal()||self.color_picker.is_some()||self.clear_confirm||self.export.is_some(){ui.disable();}ui.label("Количество фаз:");ui.add(DragValue::new(&mut self.sectors).range(2..=360));ui.label(format!("{:.2}°",360./self.sectors as f32));});});});}
 fn edit_text(&mut self,ctx:&Context){
  if self.editing_modal()||self.color_picker.is_some()||self.clear_confirm||self.export.is_some()||self.about||self.file_menu||ctx.memory(|m|m.any_popup_open())||matches!(&self.gesture,Some(Gesture::Move{..})){self.inline_rect=None;return}let Some(n)=self.edit else{self.inline_rect=None;return};let Some(i)=self.project.items.get(n)else{self.edit=None;self.inline_rect=None;return};
  let screen=self.screen(P::new(i.x,i.y));let zoom=self.project.zoom;let color=canvas_color(ctx,c(&i.color));let mut template=i.clone();let layout=self.renderer.text_layout(&template);
  let rect=inline_text::editor_rect(screen,&layout,zoom);if !rect.intersects(self.board_rect){self.inline_rect=None;return}
  let click=self.edit_click.take().map(|p|self.screen(p));let renderer=&mut self.renderer;
  let r=inline_text::inline_editor(ctx,Id::new(("board-inline-text",n)),screen,self.board_rect,&mut self.project.items[n].text,layout,zoom,color,!self.edit_focused,click,|new_text|{template.text.clear();template.text.push_str(new_text);renderer.text_layout(&template)});
  self.inline_rect=Some(r.rect);self.edit_focused=true;if r.changed{self.update_text_metrics(n);ctx.request_repaint();}
 }
 fn color_popup(&mut self,ctx:&Context){let Some(is_text)=self.color_picker else{self.color_dialog=None;return};let dialog=self.color_dialog.get_or_insert_with(||color_dialog::ColorDialog::new(if is_text{self.text_custom}else{self.custom_color}));match dialog.show(ctx){color_dialog::ColorResult::Pending=>{},color_dialog::ColorResult::Apply(color)=>{if is_text{self.text_custom=color;self.text_color=color;self.apply_text_style()}else{self.custom_color=color;self.color=color;}self.color_picker=None;self.color_dialog=None;},color_dialog::ColorResult::Cancel=>{self.color_picker=None;self.color_dialog=None;}}}
 fn about_popup(&mut self,ctx:&Context){
  if !self.about{return}
  self.update_state.poll(ctx);
  // Only the staged replacement needs a dedicated save/restart confirmation.
  if matches!(self.update_state,manual_update::State::Ready(_)){self.about=false;return}
  let px=about::logo_pixels(ctx.pixels_per_point());if px!=self.logo_px||self.logo_dark!=self.dark{self.logo=about_logo::render_logo(ctx,px,self.dark);self.logo_px=px;self.logo_dark=self.dark}
  let action=about::show_with_update(ctx,&self.logo,self.logo_px,self.update_state.inline_view());
  // Cancel and close also discard pending receivers; a download worker that
  // finishes after cancellation removes its staged candidate on send failure.
  if action.dismissed||ctx.input(|i|i.key_pressed(Key::Escape)){self.update_state.cancel();self.about=false;}
  else if action.decline_update{self.update_state.cancel();}
  else if action.install_update{if let manual_update::State::Available(r)=std::mem::take(&mut self.update_state){self.update_state=manual_update::State::download(r,ctx);}}
  else if action.check_update&&!matches!(self.update_state,manual_update::State::Checking(_)|manual_update::State::Downloading(_)|manual_update::State::Ready(_)){self.update_state.cancel();self.update_state=manual_update::State::start_check(ctx);}
 }
 fn update_popup(&mut self,ctx:&Context){
  let needs_save=!self.project.items.is_empty()||self.project_file.path().is_some()||self.edit.is_some()||self.draft.is_some();
  match self.update_state.show(ctx,needs_save){
   update_dialog::Action::None=>{},
   update_dialog::Action::Cancel=>self.update_state.cancel(),
   update_dialog::Action::Restart=>{
    if self.gesture.is_some(){self.finish();}self.finish_edit(false);
    if needs_save&&!self.save_checked(project_file::SaveMode::Current){return}
    if let manual_update::State::Ready(staged)=std::mem::take(&mut self.update_state){
     match updater::launch_install_after_clean_exit(&staged){Ok(())=>{self.radio.stop();ctx.send_viewport_cmd(ViewportCommand::Close);},Err(e)=>{self.error=Some(e);self.update_state=manual_update::State::Ready(staged);}}
    }
   },
   _=>{},
  }
 }
 fn close_export(&mut self){self.export=None;self.export_pending=None;self.export_cache=None;self.export_generation=self.export_generation.wrapping_add(1);}
 fn poll_export(&mut self,ctx:&Context){
  if let Some(rx)=&self.export_job{match rx.try_recv(){Ok((generation,cfg,result))=>{self.export_job=None;if generation==self.export_generation&&self.export.is_some(){self.export_cache=Some((cfg,result));}},Err(std::sync::mpsc::TryRecvError::Disconnected)=>{self.export_job=None;if let Some(cfg)=self.export.clone(){self.export_cache=Some((cfg,Err("Не удалось завершить экспорт".into())));}},Err(std::sync::mpsc::TryRecvError::Empty)=>ctx.request_repaint_after(std::time::Duration::from_millis(75))}}
 }
 fn export_popup(&mut self,ctx:&Context){
  self.poll_export(ctx);let Some(mut cfg)=self.export.clone()else{return};cfg.dark=self.dark;if cfg.fmt>=FORMATS.len(){cfg.fmt=0;}let mut open=true;let mut save=false;
  Window::new("Экспорт рисунка").anchor(Align2::CENTER_CENTER,Vec2::ZERO).collapsible(false).resizable(false).open(&mut open).show(ctx,|ui|{ui.set_min_width(345.);
   Grid::new("export-grid").num_columns(2).spacing(vec2(18.,10.)).show(ui,|ui|{
    ui.label("Формат файла");choose_combo(ui,"export-format",&mut cfg.fmt,&FORMATS,170.);ui.end_row();
    if cfg.fmt==PDF_FORMAT{ui.label("Формат листа");choose_combo(ui,"sheet",&mut cfg.sheet,&SHEETS,170.);ui.end_row();}
    else{ui.label("Разрешение");let old=cfg.preset;choose_combo(ui,"preset",&mut cfg.preset,&PRESETS,170.);if old!=cfg.preset&&cfg.preset==5{cfg.fmt=JPG_FORMAT;cfg.quality=72;}ui.end_row();if cfg.fmt==JPG_FORMAT{ui.label("Качество");ui.add(Slider::new(&mut cfg.quality,20..=100).suffix("%"));ui.end_row()}}
    ui.label("Ориентация");choose_combo(ui,"orientation",&mut cfg.orient,&ORIENT,170.);ui.end_row();
    ui.label("Плотность, DPI");let mut k=DPI_VALUES.iter().position(|n|*n==cfg.dpi).unwrap_or(0);choose_combo(ui,"dpi",&mut k,&DPI_LABELS,170.);cfg.dpi=DPI_VALUES[k];ui.end_row();
   });
   if let Some(b)=Export::rect(&self.project.items){if cfg.fmt==PDF_FORMAT{ui.label(format!("Размер листа: {:.0} × {:.0} мм",cfg.paper(b).0,cfg.paper(b).1));}else{let(w,h)=cfg.dimensions(b);ui.label(format!("Размер: {w} × {h} px."));}}else{ui.label("На доске пока ничего нет.");}
   let cached=self.export_cache.as_ref().filter(|(key,_)|key==&cfg).map(|(_,v)|v);
   let ready=matches!(cached,Some(Ok(_)));match cached{Some(Ok(v))=>{ui.label(format!("Размер файла: {:.1} КБ ({:.2} МБ)",v.len() as f64/1024.,v.len() as f64/1048576.));},Some(Err(e))=>{ui.label(RichText::new(e).color(Color32::from_rgb(219,94,88)));},None=>{ui.label("Расчёт…");}}
   if ui.add_enabled(ready,Button::new(RichText::new("Сохранить").color(Color32::WHITE)).fill(BLUE)).clicked(){save=true}
  });
  if !open{self.close_export();return}
  if save{if let Some((_,Ok(bytes)))=self.export_cache.as_ref().filter(|(k,_)|k==&cfg){let ext=FORMATS[cfg.fmt].to_lowercase();if let Some(mut p)=rfd::FileDialog::new().set_file_name(format!("MG Whiteboard.{ext}")).add_filter(FORMATS[cfg.fmt],&[ext.as_str()]).save_file(){if p.extension().is_none(){p.set_extension(&ext);}let suffix_ok=p.extension().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case(&ext)||cfg.fmt==JPG_FORMAT&&s.eq_ignore_ascii_case("jpeg"));if !suffix_ok{self.error=Some(format!("Расширение файла должно соответствовать выбранному формату: .{ext}"));}else if let Err(e)=std::fs::write(p,bytes){self.error=Some(e.to_string())}else{self.close_export();return}}}}
  self.export=Some(cfg.clone());let cache_hit=self.export_cache.as_ref().is_some_and(|(k,_)|k==&cfg);
  if cache_hit{self.export_pending=None;return}
  if !self.export_pending.as_ref().is_some_and(|(k,_)|k==&cfg){self.export_pending=Some((cfg.clone(),std::time::Instant::now()));}
  if self.export_job.is_none()&&self.export_pending.as_ref().is_some_and(|(_,t)|t.elapsed()>=std::time::Duration::from_millis(220)){
   let items=self.project.items.clone();let grid=self.project.grid.then(||grid_step(self.project.zoom));let generation=self.export_generation;let(tx,rx)=std::sync::mpsc::channel();let ctx=ctx.clone();
   self.export_job=Some(rx);std::thread::spawn(move||{let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||cfg.generate(&mut Renderer::new(),&items,grid))).unwrap_or_else(|_|Err("Недостаточно ресурсов для экспорта".into()));let _=tx.send((generation,cfg,result));ctx.request_repaint();});
  }
  ctx.request_repaint_after(std::time::Duration::from_millis(75));
 }

}
impl eframe::App for Whiteboard{
 fn update(&mut self,ctx:&Context,frame:&mut eframe::Frame){clipboard_image::ensure_shortcut(frame);
  if self.startup_attempt==0{ctx.send_viewport_cmd(ViewportCommand::SetTheme(SystemTheme::Light));ctx.send_viewport_cmd(ViewportCommand::Decorations(false));ctx.send_viewport_cmd(ViewportCommand::Maximized(true));self.startup_attempt=1;ctx.request_repaint_after(std::time::Duration::from_millis(120));}
  else if self.startup_attempt<=4{let thresholds=[0,120,300,600,1000];let due=thresholds[self.startup_attempt as usize];let elapsed=self.startup_at.elapsed().as_millis() as u64;if elapsed>=due{if self.fullscreen.active()||native_window::maximize(frame){self.startup_attempt=5;}else{self.startup_attempt+=1;}}if self.startup_attempt<=4{let next=thresholds[self.startup_attempt as usize];ctx.request_repaint_after(std::time::Duration::from_millis(next.saturating_sub(elapsed).max(10)));}}
  native_window::update_minimum(ctx);self.fullscreen.update(ctx,frame);self.keys(ctx);let edge_active=if self.fullscreen.active(){false}else{native_window::resize_edges(ctx)};self.toolbar_top(ctx);
  CentralPanel::default().frame(Frame::none().fill(palette(ctx).bg)).show(ctx,|ui|{
   let (response,painter)=ui.allocate_painter(ui.available_size(),Sense::click_and_drag());self.board_rect=response.rect;
   let pos=ctx.input(|i|i.pointer.interact_pos());let on_calculator=self.lc_open&&pos.is_some_and(|p|self.lc_calc.panel_rect().is_some_and(|r|r.contains(p)));let is_modal=edge_active||on_calculator||self.about||self.file_menu||self.editing_modal()||self.export.is_some()||self.color_picker.is_some()||self.clear_confirm||self.error.is_some()||ctx.memory(|m|m.any_popup_open());
   self.settle_zoom(ctx);
   if on_calculator&&self.gesture.is_some()&&!ctx.input(|i|i.pointer.primary_down()||i.pointer.middle_down()){self.finish();}
   if !is_modal{if let Some(p)=pos{let (lp,mp,ld,md,shift)=ctx.input(|i|(i.pointer.button_pressed(PointerButton::Primary),i.pointer.button_pressed(PointerButton::Middle),i.pointer.button_down(PointerButton::Primary),i.pointer.button_down(PointerButton::Middle),i.modifiers.shift));let inline_hover=self.edit.is_some_and(|n|ctx.layer_id_at(p)==Some(inline_text::editor_layer(Id::new(("board-inline-text",n)))))&&response.rect.contains(p);if response.hovered()||inline_hover{self.wheel_zoom_at(ctx,p)}let near_commit=self.tool=="Text"&&lp&&!mp&&near_text_commit_hit(&self.project.items,self.edit,self.world(p),self.project.zoom);if (response.hovered()&&!inline_hover&&(lp||mp)||inline_hover&&(mp||near_commit))&&self.gesture.is_none(){self.start(p,mp,shift)}if self.gesture.is_some()&&(ld||md){self.drag(p)}if self.gesture.is_some()&&!ld&&!md{self.finish()}}else if self.gesture.is_some(){self.finish()}}
   if !is_modal&&self.tool=="Select"&&response.double_clicked(){if let Some(p)=pos{let w=self.world(p);if self.project.items.iter().rev().any(|i|i.kind=="Text"&&i.bounds().contains(w)){self.gesture=None;self.tool="Text".into();self.enter_text(w);}}}
   self.edit_text(ctx);
   self.gpu.set_interactive_zoom(self.wheel_zoom.pending());self.gpu.draw(ctx,&painter,&mut self.renderer,&self.project.items,self.draft.as_ref(),response.rect,self.project.zoom,self.project.offset,self.project.grid.then(||grid_step(self.project.zoom)));
   if self.edit.is_none()&&(self.tool=="Select"||self.text_placing.is_some()){if let Some(b)=self.selected_bounds(){let a=self.screen(P::new(b.l,b.t));let z=self.screen(P::new(b.r,b.b));selection_box(&painter,Rect::from_two_pos(a,z));}}
   if let Some(Gesture::SelectRect{start,end})=&self.gesture{let r=Rect::from_two_pos(self.screen(*start),self.screen(*end));painter.rect_filled(r,0.,Color32::from_rgba_unmultiplied(18,101,237,26));painter.rect_stroke(r,0.,Stroke::new(1_f32,BLUE));}
   if response.hovered()&&!is_modal{if let Some(p)=pos{if self.tool=="Pen"{ctx.set_cursor_icon(CursorIcon::None);draw_cursor(&painter,p,canvas_color(ctx,self.color),false,0.)}else if self.tool=="Erase"{ctx.set_cursor_icon(CursorIcon::None);draw_cursor(&painter,p,self.color,true,self.erase_width*self.project.zoom/2.)}else if self.tool=="Hand"{ctx.set_cursor_icon(if self.gesture.is_some(){CursorIcon::Grabbing}else{CursorIcon::Grab})}else if self.tool=="Text"{ctx.set_cursor_icon(if matches!(&self.gesture,Some(Gesture::Move{..})|Some(Gesture::TextGrab{..})){CursorIcon::Grabbing}else if self.text_placing.and_then(|n|self.project.items.get(n)).is_some_and(|i|text_placement_press(i,self.world(p),self.project.zoom)!=TextPlacementPress::Dismiss)||self.text_edge_index(self.world(p)).is_some(){CursorIcon::Grab}else{CursorIcon::Text})}else if self.tool=="Fill"{ctx.set_cursor_icon(CursorIcon::None);draw_fill_cursor(&painter,p,self.color)}else if self.tool!="Select"{ctx.set_cursor_icon(CursorIcon::Crosshair)}}}
   if self.tool=="Text"&&matches!(&self.gesture,Some(Gesture::Move{..})){ctx.set_cursor_icon(CursorIcon::Grabbing);}
   if !is_modal{response.context_menu(|ui|{if ui.button("Копировать").clicked(){self.copy();ui.close_menu()}if ui.button("Вырезать").clicked(){self.copy();self.delete();ui.close_menu()}if ui.button("Вставить").clicked(){let p=pos.unwrap_or(response.rect.center());self.paste(self.world(p));ui.close_menu()}if ui.button("Удалить").clicked(){self.delete();ui.close_menu()}});}
  });
  self.toolbar_left(ctx);self.toolbar_bottom(ctx);self.text_toolbar(ctx);self.sector_toolbar(ctx);if self.lc_open&&!self.about&&!self.editing_modal()&&self.export.is_none()&&!self.clear_confirm&&self.color_picker.is_none()&&self.error.is_none(){self.lc_calc.show(ctx,&mut self.lc_open);}self.file_popup(ctx);self.color_popup(ctx);self.about_popup(ctx);self.update_popup(ctx);self.export_popup(ctx);self.clear_popup(ctx);self.process_print(ctx,frame);
  if self.error.is_some(){let mut dismiss=false;Window::new("MG Whiteboard").anchor(Align2::CENTER_CENTER,Vec2::ZERO).resizable(false).collapsible(false).show(ctx,|ui|{ui.label(self.error.as_ref().unwrap());if ui.button("Закрыть").clicked(){dismiss=true;}});if dismiss{self.error=None}}
 }
}
fn choose_combo(ui:&mut Ui,id:&str,selected:&mut usize,labels:&[&str],width:f32){
 let pal=palette(ui.ctx());let popup=ui.make_persistent_id(id);let(r,res)=ui.allocate_exact_size(vec2(width,30.),Sense::click());let p=ui.painter();p.rect_filled(r,7.,if res.hovered(){pal.active}else{pal.control});p.rect_stroke(r,7.,Stroke::new(0.8_f32,pal.outline));p.text(r.center()-vec2(7.,0.),Align2::CENTER_CENTER,labels[*selected],FontId::proportional(13.),pal.ink);let ar=pos2(r.right()-12.,r.center().y);p.add(Shape::convex_polygon(vec![ar+vec2(-3.,-1.5),ar+vec2(3.,-1.5),ar+vec2(0.,2.)],pal.ink,Stroke::NONE));if res.clicked(){ui.memory_mut(|m|m.toggle_popup(popup))}
 e::popup_below_widget(ui,popup,&res,e::PopupCloseBehavior::CloseOnClickOutside,|ui|{ui.set_width(width);for(n,label)in labels.iter().enumerate(){let (r,rs)=ui.allocate_exact_size(vec2(width,30.),Sense::click());if *selected==n||rs.hovered(){ui.painter().rect_filled(r,6.,pal.active);}ui.painter().text(r.center(),Align2::CENTER_CENTER,*label,FontId::proportional(13.),pal.ink);if rs.clicked(){*selected=n;ui.memory_mut(|m|m.close_popup());}}});
}
#[cfg(windows)]
fn open_windows_calculator()->Result<(),String>{
 use std::{ffi::OsString,os::windows::ffi::OsStringExt,path::PathBuf,process::Command};
 #[link(name="kernel32")] unsafe extern "system"{fn GetSystemDirectoryW(buffer:*mut u16,size:u32)->u32;}
 let mut buf=[0u16;32768];let n=unsafe{GetSystemDirectoryW(buf.as_mut_ptr(),buf.len() as u32)} as usize;
 if n==0||n>=buf.len(){return Err("Не удалось найти системный калькулятор Windows.".into())}
 let path=PathBuf::from(OsString::from_wide(&buf[..n])).join("calc.exe");
 Command::new(path).spawn().map(|_|()).map_err(|_|"Не удалось открыть калькулятор Windows.".into())
}
#[cfg(not(windows))]
fn open_windows_calculator()->Result<(),String>{Err("Системный калькулятор доступен в Windows.".into())}
fn main()->eframe::Result<()>{if updater::run_helper_if_requested(){return Ok(())}let img=image::load_from_memory(include_bytes!("../assets/app-256.png")).unwrap().to_rgba8();let options=eframe::NativeOptions{renderer:eframe::Renderer::Glow,hardware_acceleration:eframe::HardwareAcceleration::Preferred,persist_window:false,viewport:ViewportBuilder::default().with_title("MG Whiteboard").with_min_inner_size(native_window::NORMAL_MIN).with_maximized(true).with_decorations(false).with_resizable(true).with_icon(IconData{rgba:img.into_raw(),width:256,height:256}),..Default::default()};eframe::run_native("MG Whiteboard",options,Box::new(|cc|Ok(Box::new(Whiteboard::new(cc)))))}
