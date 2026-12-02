// ignoring GUI issues until app functionality is complete (mainly the line index numbers not ligning up correctly also includes LSP and text highlighting)
    // terminal area



mod file_system; // handle all the recursive and long file system stuff

use std::{collections::HashMap, fs, path::{Path, PathBuf}};
use eframe::{egui};

use crate::BottomPanel::{Output, Terminal, Warnings};

struct Info {
    memo_text: String,
    heading: Option<String>,
    bottom_panel_text: HashMap<String, String>
}

#[derive(PartialEq)]
enum BottomPanel {
    Terminal,
    Output,
    Warnings,
}

struct BottomTab {
    selected_tab: BottomPanel,
    visible: bool
}

struct DirectoryView {
    visible: bool
}

struct App {
    info: Info,
    bottom_panel: BottomTab,
    dir_view:DirectoryView,
    current_path: Option<PathBuf>, // store the currently open file (none means no file is currently open)
    current_dir: Option<PathBuf>, // Store the current Directory if the user opens a folder instead of a file 
    files_in_root: Vec<PathBuf> // files currently inside current dir
}

impl eframe::App for App { 

    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ) {

        if ui.input_mut(|i| i.consume_key( // shortcut to save currently open file
            egui::Modifiers::CTRL,
            egui::Key::S,
        )) {
            self.save_file();
        }

        if ui.input_mut(|i| i.consume_key( // shortcut to open termial
            egui::Modifiers::CTRL,
            egui::Key::T

        )) {
            self.flip_terminal();
        }

        if ui.input_mut(|i| i.consume_key(
            egui::Modifiers::CTRL,
            egui::Key::D,
        )) {
            self.flip_dir_view();
        }

        egui::Panel::top("menu_bar").show(ui, |ui| { // make the panel containing the menu bar
            egui::MenuBar::new().ui(ui, |ui| { // make the menubar

                ui.menu_button("File", |ui| { // create main button categories

                    if ui.button("Close").clicked() { 
                        self.info.memo_text.clear(); // clear memo text
                        self.current_path = None;
                        self.info.heading = None;
                        ui.close(); // close menu button drop down
                    }

                    if ui.button("Open Folder").clicked() {

                        if let Some(dir_path) = rfd::FileDialog::new() // pick a folder from your system
                            .pick_folder() {

                            self.files_in_root.clear();

                            if let Ok(entires) = fs::read_dir(&dir_path) {

                                for e in entires.flatten() {

                                    self.files_in_root.push(e.path());

                                }

                            }

                            self.current_dir = Some(dir_path); // store the current chosen directory

                        }

                    }

                    if ui.button("Open File").clicked() {

                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Text files", &["txt", "rs"]) // change later on
                            .pick_file() {

                            match std::fs::read_to_string(&path) { // check path (borrowed because ownership should go to currentPath)
                                Ok(contents) => {
                                    self.info.memo_text = contents; // set the memo contetns to the chosen file
                                    self.info.heading = path
                                        .file_name()
                                        .map(|name| name.to_string_lossy().into_owned()); // set heading to the currently open filename (gets the filename and converts from an OsStr to a &String to an owned string)
                                    self.current_path = Some(path); // store the current path and pass ownership
                                }

                                Err(error) => {
                                    eprintln!("Failed to open file {:?}", error); // couldnt open file
                                }
                            }

                        }

                        ui.close();

                    }

                    if ui.button("Save").clicked() {

                        self.save_file();
                        ui.close();

                    }

                    if ui.button("Save As").clicked() {

                        // can be done using rfd do later

                    }

                })

            });
        });

        if self.bottom_panel.visible {

            egui::Panel::bottom("terminal_area")
                .resizable(true)
                .default_size(ui.available_width())
                .show(ui, |ui| {

                    ui.vertical(|ui| {


                        ui.horizontal(|ui| {

                            if ui.selectable_label(self.bottom_panel.selected_tab == Terminal, "Terminal").clicked() {

                                self.bottom_panel.selected_tab = Terminal;
                            

                            }

                            if ui.selectable_label(self.bottom_panel.selected_tab == Output, "Output").clicked() {

                                self.bottom_panel.selected_tab = Output;

                            }

                            if ui.selectable_label(self.bottom_panel.selected_tab == Warnings, "Warning").clicked() {

                                self.bottom_panel.selected_tab = Warnings;

                            }

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {

                                    if ui.add(
                                        egui::Button::new("x")
                                            .fill(egui::Color32::TRANSPARENT)
                                            .stroke(egui::Stroke::NONE)   
                                    ).clicked() {

                                        self.bottom_panel.visible = false;

                                    }

                                }
                            )

                        });

                        let key = match &self.bottom_panel.selected_tab { // borrowed because it would move it out of self if it werent borrowed
                            BottomPanel::Terminal => "terminal",
                            BottomPanel::Warnings => "warning",
                            BottomPanel::Output => "output"
                        };

                        ui.add(
                                egui::TextEdit::multiline(
                                    
                                    self.info.bottom_panel_text.get_mut(key)
                                        .expect("Unable to get stored text for bottom panel")

                                ).min_size(ui.available_size())
                            )

                    });

                });

        }

        if self.dir_view.visible == true {

            egui::Panel::left("current_dir")
                .show(ui, |ui| {

                            ui.horizontal(|ui| {
                                ui.heading("Directory View");

                                if ui.add(
                                    egui::Button::new("x")
                                        .fill(egui::Color32::TRANSPARENT)
                                        .stroke(egui::Stroke::NONE)
                                ).clicked() {

                                    self.dir_view.visible = false;

                                }

                            });
                            
                            ui.separator();
                            ui.add_space(5.0);

                            egui::ScrollArea::both()
                                .show(ui, |ui| { // scroll area that contains the entire dir view

                                if let Some(root) = self.current_dir.clone() {

                                    egui::CollapsingHeader::new(
                                        root.file_name()
                                            .map(|name| name.to_string_lossy().to_string())
                                            .unwrap_or_default()
                                    ).default_open(true)
                                    .id_salt(&root) // borrowed so salt doesnt get ownership of root
                                    .show(ui, |ui| {

                                        render_directory(ui, &root, self);

                                    });

                                }


                        });
                });

            }

        egui::CentralPanel::default().show(ui, |ui| {
            self.info.ui(ui);
        });


    }
}

impl App {
    fn save_file(&self) {
        if let Some(path) = &self.current_path {
            match std::fs::write(path, &self.info.memo_text) {
                Ok(()) => {
                    println!("Saved {:?}", path);
                }
                Err(error) => {
                    eprintln!("Failed to save {:?}: {:?}", path, error);
                }
            }
        }
    }

    fn flip_terminal(&mut self) {
        let flipped = match self.bottom_panel.visible {
            true => false,
            false => true,
        };

        self.bottom_panel.visible = flipped;
    }

    fn flip_dir_view(&mut self) {
        
        let flipped = match self.dir_view.visible {
            true => false,
            false => true,
        };

        self.dir_view.visible = flipped;

    }
}

impl Info {

    fn ui(&mut self, ui: &mut egui::Ui) {
        let Self { memo_text, heading, bottom_panel_text: _ } = self; // gives mutable refrences to memo text and heading

        let mut layouter = |ui: &egui::Ui, // ensure there is no text wrapping in the text edit
                                            text:&dyn egui::TextBuffer,
                                            _wrap_width: f32| -> std::sync::Arc<egui::Galley> {
            let mut job = egui::text::LayoutJob::simple(
                text.as_str().to_owned(), // text to use 
                egui::FontId::monospace(14.0), // font id
                ui.visuals().text_color(), // colour
                f32::INFINITY // wrap width
            );

            job.wrap.max_width = f32::INFINITY;
            ui.fonts_mut(|fonts| fonts.layout_job(job))
        };

        ui.vertical_centered(|ui| {

            match heading {

                Some(name) => {
                    ui.heading(
                        egui::RichText::new(
                            name.as_str()
                        ).text_style(egui::TextStyle::Heading)
                    )
                }
                None => {
                    ui.heading("")
                }

            }

        });

        egui::ScrollArea::both()
            .show_viewport(ui, |ui, viewport| { // gives ui context and viewport area also adds content to the scroll area

                ui.horizontal_top(|ui| {

                    // Commented out because the current approach causes a lot of lag for big files

                    // ui.vertical(|ui| {
                    //     ui.spacing_mut().item_spacing.y = 0.0;
                    //     let line_count = memo_text.lines().count().max(1);

                    //     for i in 1..=line_count {

                    //         ui.label(i.to_string());

                    //     }
                    // });

                    // lazy loading line idexes (still needs to be fixed since line indexes drift)

                    let font_id = egui::FontId::monospace(14.0);

                    let line_heights = ui.fonts_mut(|fonts| { // get the height of each row so that line indexes match
                        fonts.row_height(&font_id)
                    });

                    // println!("{:?}", line_heights); // debug

                    let total_lines = memo_text.lines().count().max(1);

                    let line_index_width = 45.0; // size of the line index gutter

                    let first_line = ((viewport.min.y / line_heights).floor() as usize)
                        .min(total_lines); // top of screen y divided by line heights (min.y is the y is the lowest y for the viewport and max.y is the biggest y)

                    let last_line = ((viewport.max.y / line_heights).ceil() as usize)
                        .min(total_lines); // bottom of screen y divided by line heights (ceil and floor to include very last and very first lines even if only slightly visible)

                    // .min is an upper limit if the calculation exceeds total lines it returns total lines and .max is a lower limit it returns the smaller of the two (dumbass naming)

                    let lines_visible = last_line - first_line; // simplify into a variable possibly useful later on

                    ui.allocate_ui(
                        egui::vec2(line_index_width, ui.available_height()), 
                        |ui| {

                            ui.with_layout(
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {

                                    ui.spacing_mut().item_spacing.y = 0.0;

                                    ui.add_space(
                                        first_line as f32 * line_heights
                                    ); // calculate the amounts of fakes lines to allocate space for to keep the current indexes in the view port

                                    for line_num in first_line..last_line { // create labels for first visible line to last visible line

                                        ui.allocate_ui(egui::vec2(ui.available_width(), line_heights),
                                        |ui| {

                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| { // align the line index to the right horizontally and in the center vertically

                                                ui.label(
                                                    egui::RichText::new((line_num+1).to_string())
                                                        .font(font_id.clone())   
                                                )

                                            });

                                        });

                                    }

                                    ui.add_space((total_lines-last_line) as f32 * line_heights); // add space after the line indexes so it doesnt go to the very bottom of the document

                                }
                            );

                        }
                    );


                    ui.add(
                        egui::TextEdit::multiline(memo_text) // use ::show eventually for galley
                            .font(egui::FontId::monospace(14.0))
                            //.desired_width(f32::INFINITY) // set the desired width to undefined (any width is fine)
                            .min_size(ui.available_size())
                            .layouter(&mut layouter) // custom text styling and disbales wrapping

                    );

                });

            });

    }
}

fn render_directory(
    ui: &mut egui::Ui, // current ui context
    path: &Path, // path currently being rendered
    app: &mut App, // hand it a mutable instance to the current app instance (so it has variables like memo text)
) { // handle recursively rendering the directory view contents

    let contents = file_system::dir_contents(path); // get the paths inside the current dir

    for p in &contents { // contents borrowed so that p doesnt take ownership of paths (allows us to keep the paths)

        let name = p.file_name() // get the name for the path
            .unwrap()
            .to_string_lossy()
            .to_string();

        if p.is_file() { // path is a file

            if ui.selectable_label(
                app.current_path.as_ref() == Some(p),
                &name,
            ).clicked() {

                match fs::read_to_string(p) {

                    Ok(content) => {


                        // set content heading and current path to the correct values
                        app.info.memo_text = content;
                        app.info.heading = Some(name);
                        app.current_path = Some(p.clone());

                    }

                    Err(error) => {

                        eprintln!("Couldnt read file {:?} error {:?} occured", p, error);

                    }

                }

            }

        } else if p.is_dir() { // path is a dir

            let colour = match name.as_str() { // basically a switch statement
                "src" => egui::Color32::from_rgb(20, 100, 20),
                "dist" => egui::Color32::from_rgb(20, 20, 100),
                ".git" => egui::Color32::from_rgb(100, 20, 20),
                "target" => egui::Color32::from_rgb(20, 20, 100),
                _ => ui.visuals().text_color(), // none of the above
            };
            
            egui::CollapsingHeader::new(
                egui::RichText::new(
                    &name
                ).color(colour)
                
            )
                .default_open(match name.as_str() {

                    "src" => true,
                    _ => false
                    
                })
                .id_salt(p)
                .show(ui, |ui| {

                    render_directory(ui, p, app); // recall render directory so it gets the sub directories inside this dir

                });


        }


    }

}



fn main() -> eframe::Result {

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 300.0])
            .with_title("Zip"),

        ..Default::default()
    };

    eframe::run_native(
        "Zip",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());

            Ok(Box::new(App {
                info: Info {
                    memo_text: String::new(),
                    heading: None,
                    bottom_panel_text: HashMap::from([ // text for each of the menus in the bottom panel

                        (String::from("terminal"), String::new()),
                        (String::from("output"), String::new()),
                        (String::from("warning"), String::new())
                        

                    ]),
                },

                bottom_panel: BottomTab {
                    selected_tab: Terminal,
                    visible: true
                },

                dir_view: DirectoryView { visible: true },

                current_path: None,
                current_dir: None,
                files_in_root: Vec::new()
            }))
        }),
    )
}