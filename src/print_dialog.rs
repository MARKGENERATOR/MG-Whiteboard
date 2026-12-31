//! Modern day/night in-app print settings and real selected-driver preview.
//! Discovery/DEVMODE inspection runs off the UI thread and never spools.
use crate::{model::Item,render::Renderer,print_board::{self,PrinterInfo,PrinterOptions,PrinterGeometry,PrintSelection},ui::{card_for,palette}};
use egui::*;
use std::{sync::mpsc::{self,Receiver,TryRecvError},time::Duration};

pub enum PrintAction{Pending,Cancel,Submit(PrintSelection,Option<f32>),Advanced(Option<f32>)}
enum Work{List(Receiver<Result<Vec<PrinterInfo>,String>>),Options(String,Receiver<Result<PrinterOptions,String>>),Preview(PrintSelection,Receiver<Result<PrinterGeometry,String>>)}
struct Preview{geometry:PrinterGeometry,texture:TextureHandle,key:PrintSelection,dark:bool,grid:Option<f32>}
pub struct PrintDialog{
    printers:Vec<PrinterInfo>,selection:Option<PrintSelection>,options:Option<PrinterOptions>,options_for:Option<String>,
    inspected:Option<PrintSelection>,preview:Option<Preview>,work:Option<Work>,error:Option<String>,orientation:Orientation,content_bounds:Option<Option<crate::model::B>>,print_grid:bool,
    #[cfg(test)] action_rects:Option<(Rect,Rect)>,
    #[cfg(test)] grid_rect:Rect,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Orientation{Auto,Portrait,Landscape}
impl Orientation{fn resolve(self,bounds:Option<crate::model::B>)->bool{match self{Self::Auto=>print_board::auto_landscape(bounds),Self::Portrait=>false,Self::Landscape=>true}}}
fn worker<T:Send+'static>(f:impl FnOnce()->Result<T,String>+Send+'static)->Receiver<Result<T,String>>{
    let(tx,rx)=mpsc::channel();std::thread::spawn(move||{let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_|Err("Ошибка драйвера печати".into()));let _=tx.send(result);});rx
}
const PRINT_ACTION_HEIGHT:f32=36.;const PRINT_ACTION_WIDTH:f32=110.;const PRINT_ACTION_TEXT:f32=17.;
fn bold_font(size:f32)->FontId{FontId::new(size,crate::about::title_font().family)}
fn footer_button(ui:&mut Ui,label:&str,enabled:bool,primary:bool)->Response{
    let p=palette(ui.ctx());let dark=ui.ctx().style().visuals.dark_mode;
    let (rect,response)=ui.allocate_exact_size(vec2(PRINT_ACTION_WIDTH,PRINT_ACTION_HEIGHT),if enabled{Sense::click()}else{Sense::hover()});
    let fill=if primary{p.blue}else if dark{p.control}else{Color32::from_rgb(236,238,241)};
    let fill=if !enabled{fill.gamma_multiply(0.45)}else if response.is_pointer_button_down_on(){fill.gamma_multiply(0.85)}else if response.hovered(){fill.gamma_multiply(0.93)}else{fill};
    let color=if primary{Color32::WHITE}else{p.ink};let color=if enabled{color}else{color.gamma_multiply(0.7)};
    let galley=ui.ctx().fonts(|f|f.layout_no_wrap(label.to_owned(),bold_font(PRINT_ACTION_TEXT),color));
    ui.painter().rect_filled(rect,9.,fill);ui.painter().galley(rect.center()-galley.mesh_bounds.center().to_vec2(),galley,color);
    response.widget_info(||WidgetInfo::labeled(WidgetType::Button,enabled,label));
    if enabled&&response.hovered(){ui.ctx().set_cursor_icon(CursorIcon::PointingHand);}
    response
}
fn preview_key(s:&PrintSelection)->PrintSelection{let mut key=s.clone();key.copies=1;key}
fn layout_paper(area:Rect,geometry:PrinterGeometry)->(Rect,Rect){
    let (w,h)=geometry.paper_inches();let aspect=(w/h.max(0.001)).clamp(0.02,50.) as f32;
    let max=area.size()-vec2(24.,24.);let mut size=vec2(max.x,max.x/aspect);if size.y>max.y{size=vec2(max.y*aspect,max.y)}
    let paper=Rect::from_center_size(area.center(),size);let f=geometry.printable_fraction();
    let printable=Rect::from_min_max(paper.min+vec2(paper.width()*f[0],paper.height()*f[1]),paper.min+vec2(paper.width()*f[2],paper.height()*f[3]));(paper,printable)
}
impl PrintDialog{
    pub fn new(canvas_grid:bool)->Self{Self{printers:vec![],selection:None,options:None,options_for:None,inspected:None,preview:None,work:Some(Work::List(worker(print_board::printers))),error:None,orientation:Orientation::Auto,content_bounds:None,print_grid:canvas_grid,#[cfg(test)]action_rects:None,#[cfg(test)]grid_rect:Rect::NOTHING}}
    fn effective_grid(&self,step:f32)->Option<f32>{self.print_grid.then_some(step)}
    fn refresh(&mut self){if self.work.is_none(){self.printers.clear();self.selection=None;self.options=None;self.options_for=None;self.inspected=None;self.preview=None;self.error=None;self.orientation=Orientation::Auto;self.work=Some(Work::List(worker(print_board::printers)));}}
    fn receive(&mut self,ctx:&Context,renderer:&mut Renderer,items:&[Item],grid:Option<f32>,dark:bool){
        let Some(work)=self.work.take()else{return};
        match work{
            Work::List(rx)=>match rx.try_recv(){
                Ok(Ok(list))=>{self.printers=list;self.selection=self.printers.first().map(|p|PrintSelection{printer:p.name.clone(),paper:None,landscape:None,copies:1});self.error=if self.printers.is_empty(){Some("Windows не обнаружила установленных принтеров.".into())}else{None};}
                Ok(Err(e))=>self.error=Some(e),Err(TryRecvError::Empty)=>self.work=Some(Work::List(rx)),Err(TryRecvError::Disconnected)=>self.error=Some("Не удалось получить список принтеров".into()),
            },
            Work::Options(name,rx)=>match rx.try_recv(){
                Ok(result)=>{if self.selection.as_ref().is_some_and(|s|s.printer==name){match result{Ok(options)=>{if let Some(s)=self.selection.as_mut(){s.paper=print_board::preferred_paper(&options);s.landscape=options.orientation_supported.then(||self.orientation.resolve(self.content_bounds.flatten()));}self.options=Some(options);self.error=None},Err(e)=>self.error=Some(e)}}}
                Err(TryRecvError::Empty)=>self.work=Some(Work::Options(name,rx)),Err(TryRecvError::Disconnected)=>self.error=Some("Не удалось получить параметры принтера".into()),
            },
            Work::Preview(key,rx)=>match rx.try_recv(){
                Ok(result)=>{if self.selection.as_ref().is_some_and(|s|preview_key(s)==key){match result{Ok(geometry)=>self.build_preview(ctx,renderer,items,grid,dark,key,geometry),Err(e)=>self.error=Some(e)}}}
                Err(TryRecvError::Empty)=>self.work=Some(Work::Preview(key,rx)),Err(TryRecvError::Disconnected)=>self.error=Some("Предпросмотр недоступен".into()),
            },
        }
    }
    fn build_preview(&mut self,ctx:&Context,renderer:&mut Renderer,items:&[Item],grid:Option<f32>,dark:bool,key:PrintSelection,geometry:PrinterGeometry){
        match print_board::render_preview(renderer,items,grid,dark,geometry){
            Ok((pix,_))=>{let img=ColorImage::from_rgba_premultiplied([pix.width() as usize,pix.height() as usize],pix.data());let texture=ctx.load_texture("printer-page-preview",img,TextureOptions::LINEAR);self.preview=Some(Preview{geometry,texture,key,dark,grid});self.error=None;}
            Err(e)=>{self.preview=None;self.error=Some(e);}
        }
    }
    fn next_work(&mut self){
        if self.work.is_some(){return}let Some(selected)=self.selection.as_ref()else{return};
        if self.options_for.as_ref()!=Some(&selected.printer){
            let name=selected.printer.clone();self.options_for=Some(name.clone());self.options=None;self.preview=None;self.inspected=None;self.error=None;
            let requested=name.clone();self.work=Some(Work::Options(name,worker(move||print_board::options(&requested))));return;
        }
        if self.options.is_none(){return}let key=preview_key(selected);
        if self.inspected.as_ref()!=Some(&key){self.inspected=Some(key.clone());self.preview=None;self.error=None;let request=key.clone();self.work=Some(Work::Preview(key,worker(move||print_board::inspect(&request))));}
    }
    pub fn show(&mut self,ctx:&Context,renderer:&mut Renderer,items:&[Item],grid_step:f32,dark:bool)->PrintAction{
        let grid=self.effective_grid(grid_step);
        if self.content_bounds.is_none(){self.content_bounds=Some(print_board::visible_bounds(renderer,items));}self.receive(ctx,renderer,items,grid,dark);if self.orientation==Orientation::Auto{if let Some(s)=self.selection.as_mut(){if s.landscape.is_some(){s.landscape=Some(self.orientation.resolve(self.content_bounds.flatten()));}}}self.next_work();
        if let Some(p)=self.preview.as_ref(){if p.dark!=dark||p.grid!=grid{let key=p.key.clone();let geometry=p.geometry;self.build_preview(ctx,renderer,items,grid,dark,key,geometry);}}
        if self.work.is_some(){ctx.request_repaint_after(Duration::from_millis(100));}
        let mut action=PrintAction::Pending;let pal=palette(ctx);
        if ctx.input(|i|i.key_pressed(Key::Escape))&&!ctx.memory(|m|m.any_popup_open()){return PrintAction::Cancel}
        let screen=ctx.screen_rect();let width=(screen.width()-64.).clamp(420.,746.);let preview_w=(width*0.43).max(150.);let compact=width<650.;let preview_h=(screen.height()-if compact{190.}else{140.}).clamp(140.,405.);let controls_w=(width-preview_w-18.).max(220.);
        Area::new(Id::new("custom-print-dialog")).anchor(Align2::CENTER_CENTER,Vec2::ZERO).order(Order::Foreground).movable(false).show(ctx,|ui|{
            card_for(ctx).inner_margin(Margin::same(20.)).show(ui,|ui|{
                ui.set_width(width);ui.spacing_mut().item_spacing=vec2(8.,6.);ui.style_mut().text_styles.insert(TextStyle::Body,FontId::proportional(15.));ui.style_mut().text_styles.insert(TextStyle::Button,FontId::proportional(15.));
                ui.horizontal(|ui|{ui.heading(RichText::new("Печать").font(bold_font(23.)).color(pal.ink));ui.with_layout(Layout::right_to_left(Align::Center),|ui|{if ui.button("✕").on_hover_text("Закрыть").clicked(){action=PrintAction::Cancel;}});});
                ui.label(RichText::new("Выберите принтер и параметры листа.").size(15.).color(pal.soft));
                ui.add_space(5.);
                ui.horizontal_top(|ui|{
                    ui.allocate_ui_with_layout(vec2(preview_w,preview_h),Layout::top_down(Align::Center),|ui|{
                        let(r,_)=ui.allocate_exact_size(vec2(preview_w,preview_h),Sense::hover());let paint=ui.painter();paint.rect_filled(r,12.,pal.control);
                        if let Some(p)=self.preview.as_ref(){let(paper,inside)=layout_paper(r,p.geometry);paint.rect_filled(paper.translate(vec2(2.,3.)),1.,Color32::from_black_alpha(42));paint.rect_filled(paper,1.,Color32::WHITE);paint.image(p.texture.id(),inside,Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),Color32::WHITE);paint.rect_stroke(paper,1.,Stroke::new(0.7_f32,pal.outline));}
                        else{paint.text(r.center(),Align2::CENTER_CENTER,if self.work.is_some(){"Подготовка предпросмотра…"}else{"Предпросмотр недоступен"},FontId::proportional(15.),pal.soft);}
                    });
                    ui.add_space(12.);
                    ui.allocate_ui_with_layout(vec2(controls_w,preview_h),Layout::top_down(Align::Min),|ui|{
                        ScrollArea::vertical().max_height(preview_h).auto_shrink([false,false]).show(ui,|ui|{ui.set_width(controls_w-14.);let controls_w=controls_w-14.;
                        let toggle=ui.checkbox(&mut self.print_grid,RichText::new("Печатать сетку").size(15.).color(pal.ink));
                        #[cfg(test)]{self.grid_rect=toggle.rect;}
                        if toggle.changed(){ctx.request_repaint();}
                        ui.label(RichText::new("Принтер").font(bold_font(15.5)).color(pal.ink));
                        let name=self.selection.as_ref().map(|s|s.printer.clone()).unwrap_or_else(||"Нет принтера".into());
                        let mut picked=name.clone();
                        ComboBox::from_id_source("print-printer").width(controls_w).selected_text(&name).show_ui(ui,|ui|{for p in &self.printers{ui.selectable_value(&mut picked,p.name.clone(),if p.is_default{format!("{} (по умолчанию)",p.name)}else{p.name.clone()});}});
                        if picked!=name{self.selection=Some(PrintSelection{printer:picked,paper:None,landscape:None,copies:1});self.orientation=Orientation::Auto;self.options=None;self.preview=None;self.inspected=None;self.error=None;ctx.request_repaint();}
                        ui.add_space(5.);
                        ui.label(RichText::new("Размер бумаги").font(bold_font(15.5)).color(pal.ink));
                        if let (Some(options),Some(s))=(self.options.as_ref(),self.selection.as_mut()){
                            let selected=s.paper.and_then(|code|options.papers.iter().find(|p|p.code==code)).map(|p|p.name.as_str()).unwrap_or("По умолчанию");let before=s.paper;
                            ComboBox::from_id_source("print-paper").width(controls_w).selected_text(selected).show_ui(ui,|ui|{ui.selectable_value(&mut s.paper,None,"По умолчанию");for p in &options.papers{let label=if let Some((w,h))=p.tenth_mm{format!("{}  ({} × {} мм)",p.name,w as f32/10.,h as f32/10.)}else{p.name.clone()};ui.selectable_value(&mut s.paper,Some(p.code),label);}});
                            if before!=s.paper{self.preview=None;ctx.request_repaint();}
                            ui.add_space(4.);ui.label(RichText::new("Ориентация").font(bold_font(15.5)).color(pal.ink));
                            if options.orientation_supported{let old=s.landscape;ui.horizontal(|ui|{ui.selectable_value(&mut self.orientation,Orientation::Auto,"Авто");ui.selectable_value(&mut self.orientation,Orientation::Portrait,"Книжная");ui.selectable_value(&mut self.orientation,Orientation::Landscape,"Альбомная");});s.landscape=Some(self.orientation.resolve(self.content_bounds.flatten()));if old!=s.landscape{self.preview=None;ctx.request_repaint();}}
                            else{ui.label(RichText::new("Настройки драйвера").color(pal.soft));}
                            ui.add_space(8.);ui.horizontal(|ui|{ui.label(RichText::new("Копий").font(bold_font(15.5)).color(pal.ink));ui.add(DragValue::new(&mut s.copies).range(1..=99).speed(1.));});
                        }else{ui.add_enabled(false,Button::new("Параметры недоступны"));}
                        if let Some(p)=self.preview.as_ref(){let(w,h)=p.geometry.paper_inches();ui.add_space(5.);ui.label(RichText::new(format!("Лист {:.0} × {:.0} мм · 1 страница",w*25.4,h*25.4)).color(pal.soft));}
                        if let Some(e)=self.error.as_ref(){ui.add_space(4.);ui.label(RichText::new(e).color(pal.soft));}
                        if self.work.is_some(){ui.label(RichText::new("Получение данных Windows…").color(pal.soft));}
                        if ui.add_enabled(self.work.is_none(),Button::new("Обновить принтеры")).clicked(){self.refresh();ctx.request_repaint();}
                        });
                    });
                });
                ui.add_space(8.);ui.separator();
                let chosen_grid=self.effective_grid(grid_step);
                let ready=self.work.is_none()&&self.selection.as_ref().is_some_and(|s|s.validate().is_ok()&&self.preview.as_ref().is_some_and(|p|p.key==preview_key(s)&&p.grid==chosen_grid&&p.dark==dark));
                let mut advanced=false;
                let mut buttons=|ui:&mut Ui|{
                    ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                        let print=footer_button(ui,"Печать",ready,true);if print.clicked()&&ready{if let Some(s)=self.selection.clone(){action=PrintAction::Submit(s,chosen_grid)}}
                        let cancel=footer_button(ui,"Отмена",true,false);if cancel.clicked(){action=PrintAction::Cancel;}
                        #[cfg(test)]{self.action_rects=Some((cancel.rect,print.rect));}
                    });
                };
                if compact{
                    if ui.button("Дополнительные параметры Windows…").clicked(){advanced=true;}
                    buttons(ui);
                }else{
                    ui.horizontal(|ui|{if ui.button("Дополнительные параметры Windows…").clicked(){advanced=true;}buttons(ui);});
                }
                if advanced{action=PrintAction::Advanced(chosen_grid);}
            });
        });
        // A paper/printer/orientation change invalidates preview. Next frame
        // obtains the exact resolved driver geometry before enabling Print.
        self.next_work();action
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn preview_rect_tracks_real_printable_margins_and_physical_aspect(){
        let geo=PrinterGeometry{metrics:print_board::PrinterMetrics{width:4800,height:7200,dpi_x:600,dpi_y:1200},full_width:5100,full_height:8400,offset_x:120,offset_y:480};
        let (sheet,image)=layout_paper(Rect::from_min_size(Pos2::ZERO,vec2(340.,400.)),geo);
        assert!((sheet.width()/sheet.height()-8.5/7.).abs()<0.001);assert!(sheet.contains_rect(image));assert!((image.width()/sheet.width()-4800./5100.).abs()<0.001);
        let m=geo.preview_metrics();assert!(m.width<=850&&m.height<=850);assert!((m.width as f32/m.height as f32-8./6.).abs()<0.02);
    }
    #[test]fn auto_and_manual_orientation_modes_resolve_without_driver_defaults(){let wide=[Item{kind:"Rectangle".into(),w:200.,h:60.,..Default::default()}];let mut renderer=Renderer::new();let bounds=print_board::visible_bounds(&mut renderer,&wide);assert!(Orientation::Auto.resolve(bounds));assert!(!Orientation::Portrait.resolve(bounds));assert!(Orientation::Landscape.resolve(None));}
    fn fixture(canvas_grid:bool)->(PrintDialog,Vec<Item>,PrinterGeometry){
        let selection=PrintSelection{printer:"Synthetic A4".into(),paper:Some(9),landscape:Some(false),copies:1};
        let options=PrinterOptions{papers:vec![print_board::PaperInfo{code:9,name:"A4".into(),tenth_mm:Some((2100,2970))}],default_paper:Some(9),landscape:false,orientation_supported:true};
        let items=vec![Item{kind:"Rectangle".into(),x:20.,y:10.,w:60.,h:100.,..Default::default()}];
        let geo=PrinterGeometry{metrics:print_board::PrinterMetrics{width:780,height:1120,dpi_x:100,dpi_y:100},full_width:827,full_height:1169,offset_x:20,offset_y:20};
        (PrintDialog{printers:vec![PrinterInfo{name:selection.printer.clone(),is_default:true}],selection:Some(selection.clone()),options:Some(options),options_for:Some(selection.printer.clone()),inspected:Some(selection),preview:None,work:None,error:None,orientation:Orientation::Auto,content_bounds:None,print_grid:canvas_grid,action_rects:None,grid_rect:Rect::NOTHING},items,geo)
    }
    fn context(dark:bool)->Context{
        let ctx=Context::default();crate::ui::set_theme(&ctx,dark);ctx.style_mut(|s|s.animation_time=0.);
        let mut defs=FontDefinitions::default();crate::ui::add_bottom_fonts(&mut defs);defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));crate::about::add_fonts(&mut defs,None);ctx.set_fonts(defs);ctx
    }
    fn synthetic_frame(ctx:&Context,screen:Rect,d:&mut PrintDialog,r:&mut Renderer,items:&[Item],geo:PrinterGeometry,dark:bool,events:Vec<Event>)->(PrintAction,FullOutput){
        let mut action=PrintAction::Pending;let out=ctx.run(RawInput{screen_rect:Some(screen),events,..Default::default()},|ctx|{if d.preview.is_none(){let key=d.selection.clone().unwrap();d.build_preview(ctx,r,items,d.effective_grid(32.),dark,key,geo);}action=d.show(ctx,r,items,32.,dark);});(action,out)
    }
    #[test]fn grid_checkbox_initial_state_and_actual_submit_follow_preview_in_both_themes(){
        for dark in [false,true]{for initially in [false,true]{
            let ctx=context(dark);let(mut d,items,geo)=fixture(initially);let mut renderer=Renderer::new();let screen=Rect::from_min_size(Pos2::ZERO,vec2(854.,480.));
            synthetic_frame(&ctx,screen,&mut d,&mut renderer,&items,geo,dark,vec![]);synthetic_frame(&ctx,screen,&mut d,&mut renderer,&items,geo,dark,vec![]);
            assert_eq!(d.preview.as_ref().unwrap().grid,initially.then_some(32.));let old=d.preview.as_ref().unwrap().texture.id();let p=d.grid_rect.center();assert!(screen.contains(p));
            let event=|p,pressed|Event::PointerButton{pos:p,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
            synthetic_frame(&ctx,screen,&mut d,&mut renderer,&items,geo,dark,vec![Event::PointerMoved(p),event(p,true)]);
            synthetic_frame(&ctx,screen,&mut d,&mut renderer,&items,geo,dark,vec![event(p,false)]);
            assert_eq!(d.print_grid,!initially);
            synthetic_frame(&ctx,screen,&mut d,&mut renderer,&items,geo,dark,vec![]);
            assert_eq!(d.preview.as_ref().unwrap().grid,(!initially).then_some(32.));assert_ne!(d.preview.as_ref().unwrap().texture.id(),old);
            let p=d.action_rects.unwrap().1.center();synthetic_frame(&ctx,screen,&mut d,&mut renderer,&items,geo,dark,vec![Event::PointerMoved(p),event(p,true)]);
            let(action,_)=synthetic_frame(&ctx,screen,&mut d,&mut renderer,&items,geo,dark,vec![event(p,false)]);
            assert!(matches!(action,PrintAction::Submit(_,grid) if grid==(!initially).then_some(32.)));
            let(on,_)=print_board::render_preview(&mut renderer,&items,Some(32.),dark,geo).unwrap();let(off,_)=print_board::render_preview(&mut renderer,&items,None,dark,geo).unwrap();assert_ne!(on.data(),off.data());
        }}
    }
    #[test]fn print_footer_uses_equal_centered_bold_labels_at_high_dpi(){
        for dark in [false,true]{let ctx=context(dark);let(mut d,items,geo)=fixture(true);let mut renderer=Renderer::new();
            for dimensions in [vec2(1280.,720.),vec2(854.,480.),vec2(640.,360.)]{let screen=Rect::from_min_size(Pos2::ZERO,dimensions);
                synthetic_frame(&ctx,screen,&mut d,&mut renderer,&items,geo,dark,vec![]);let(_,out)=synthetic_frame(&ctx,screen,&mut d,&mut renderer,&items,geo,dark,vec![]);
                let(cancel,print)=d.action_rects.unwrap();assert_eq!(cancel.size(),print.size());assert!(screen.contains_rect(cancel)&&screen.contains_rect(print),"footer clipped at {dimensions:?}: {cancel:?} {print:?}");assert!((cancel.center().y-print.center().y).abs()<0.1);
                for(label,rect)in [("Отмена",cancel),("Печать",print)]{
                    let found=out.shapes.iter().find_map(|s|match &s.shape{Shape::Text(t) if t.galley.text()==label&&t.galley.job.sections.iter().all(|part|part.format.font_id==bold_font(PRINT_ACTION_TEXT))=>Some(t.galley.mesh_bounds.translate(t.pos.to_vec2())),_=>None}).expect("real bold button face");
                    assert!(rect.contains_rect(found));assert!(found.center().distance(rect.center())<0.1);
                }
            }
        }
    }
    #[test]fn empty_printer_list_does_not_make_print_action(){let mut d=PrintDialog{printers:vec![],selection:None,options:None,options_for:None,inspected:None,preview:None,work:None,error:None,orientation:Orientation::Auto,content_bounds:None,print_grid:false,action_rects:None,grid_rect:Rect::NOTHING};d.next_work();assert!(d.selection.is_none()&&d.work.is_none());}
}
