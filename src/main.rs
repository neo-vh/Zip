// ignoring GUI issues until app functionality is complete (mainly the line index numbers not ligning up correctly also includes LSP and text highlighting)
    // 



mod file_system; // handle all the recursive and long file system stuff

use std::{collections::HashMap, fs, path::{Path, PathBuf}};
use eframe::{egui};
use serde::Deserialize;

use crate::BottomPanel::{Output, Terminal, Warnings}; // shortens the names for the BottomPanel enums

const CONFIG_NAME: &str = "zip_config.json"; // expected name for the config file

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
struct UserConfig { // user customisable options

    // Appearance
    theme: String,
    text_colour: String,
    background_colour: String,
    accent_colour: String,
    font_size: f32,
    editor_colour: String,
    terminal_area_colour: String,

    // Find Bar

    find_bar_configs: HashMap<String, HashMap<String, String>>,


    // Editor
    show_line_numbers: bool,
    line_number_width: f32,
    //word_wrap: bool,
    //tab_size: usize,
    syntax_highlighting: bool,

    // Directory view
    directory_resizable: bool,
    accent_overides_folder: bool,
    directory_visible: bool,
    directory_width: f32,
    auto_expand_folders: Vec<String>,
    ignored_folders: Vec<String>,
    folder_colours: HashMap<String, String>,
    file_colours: HashMap<String, String>,

    // Bottom panel
    bottom_panel_resizable: bool,
    bottom_panel_visible: bool,
    bottom_panel_height: f32,
    default_bottom_tab: String,

    // Window
    window_width: f32,
    window_height: f32,

    languages: HashMap<
        String, HashMap< // filename and keywords
            String, HashMap< // keywords and colours (hex)
                String, String // keywords and their colours (name colour and definer colour)
                >
            >
    >,

    custom_highlight_override: bool,

    close_button: HashMap<String, String>,
    min_button: HashMap<String, String>,
    max_button: HashMap<String, String>
}

impl Default for UserConfig { // allow me to have a default function so I dont manually have to set 4 thousand values when giving egui the values
    fn default() -> Self {
        Self {
            // Appearance
            theme: "dark".into(),
            text_colour: "#D4D4D4".into(),
            background_colour: "#1E1E1E".into(),
            accent_colour: "#4C8BF5".into(),
            font_size: 14.0,
            editor_colour: "#000000".into(),
            terminal_area_colour: "#000000".into(),

            // Editor
            show_line_numbers: true,
            line_number_width: 45.0,
            //word_wrap: false,
            //tab_size: 4,
            syntax_highlighting: true,

            // Directory view
            directory_resizable: true,
            accent_overides_folder: true,
            directory_visible: true,
            directory_width: 200.0,
            auto_expand_folders: vec!["src".into()],
            ignored_folders: vec![
                ".git".into(),
                "target".into(),
            ],
            folder_colours: HashMap::from([
                ("src".into(), "#146414".into()),
                ("dist".into(), "#141464".into()),
                (".git".into(), "#641414".into()),
                ("target".into(), "#141464".into()),
            ]),
            file_colours: HashMap::new(),

            // Bottom panel (Terminal, Warnings, and Ouput)
            bottom_panel_resizable: true,
            bottom_panel_visible: true,
            bottom_panel_height: 180.0,
            default_bottom_tab: "terminal".into(),

            // Window
            window_width: 400.0,
            window_height: 300.0,

            languages: HashMap::new(), // the hashmap containing all the syntax highlighting information
            custom_highlight_override: false, // custom colours dont by default override the categoric ones

            close_button: HashMap::new(),
            min_button: HashMap::new(),
            max_button: HashMap::new(),
            find_bar_configs: HashMap::new(), // all the colour settings
        }
    }
}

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
    search_query: String,
    find_open: bool,
    config: UserConfig, // the user configs read from a json file on request
    info: Info,
    bottom_panel: BottomTab,
    dir_view:DirectoryView,
    current_path: Option<PathBuf>, // store the currently open file (none means no file is currently open)
    current_dir: Option<PathBuf>, // Store the current Directory if the user opens a folder instead of a file 
    files_in_root: Vec<PathBuf>, // files currently inside current dir
    loaded_files: HashMap<PathBuf, String> // files the user has already opened are added here for quick open (key is the path value is the files contents)
}

fn hex_to_colour(hex: &str) -> Option<egui::Color32> { // turn a string hex into its decoded rgb and then a color32

    let hex = hex.strip_prefix("#")?; // removes the hex prefix and checks if its there or not

    if hex.len() != 6 {
        return None;
    }


    // get the hex values seperately
    let red_string = &hex[0..2];
    let green_string = &hex[2..4];
    let blue_string = &hex[4..6];


    // turn them into usable (unsigned so cant be negative and 8 bit because hex has max values of 0-255) u8 integers
    let r = u8::from_str_radix(red_string, 16).ok()?;
    let g = u8::from_str_radix(green_string, 16).ok()?;
    let b = u8::from_str_radix(blue_string, 16).ok()?;

    Some(egui::Color32::from_rgb(r, g, b))



}

fn syntax_highlighting(
    text: &str, // the text to use for the highlighting job under the table
    language_config: Option< // the keywords and their colours to apply to the text above (option because file extension could be none or not included in options)
        &HashMap<
            String, HashMap<
                String, String
            >
        >    
    >,
    default_colour: egui::Color32, // the default colour incase the condom doesnt work
    font_size: f32, // the default font size to ensure the font size stays consistent will help with line rendering
    overide_custom: bool
) -> egui::text::LayoutJob {

    let mut job = egui::text::LayoutJob::default();

    let font = egui::FontId::monospace(font_size);

    job.wrap.max_width = f32::INFINITY;

    // loop through and apply the highlighting to the keywords

    // for word in text.split_whitespace() { // loop through every word seperated by whitespace in the text given

    // below code works but doesnt preserve spaces

    //     let colour = keywords
    //         .and_then(|map| map.get(word))
    //         .and_then(|hex| hex_to_colour(hex))
    //         .unwrap_or(default_colour); // get the keywords desired colour is none if there is no colour thus will be used as default colour

    //     job.append(word, 0.0, egui::TextFormat {
    //         font_id: font.clone(),
    //         color: colour,
    //         ..Default::default()
    //     });

    // }

    // same loop but preserve new lines and spaces (add comments to actually remember what this does eventually ts confusing as fuck)

    let mut start_index = 0;
    let mut unappended_start = 0; // keep track of where the unappended slice starts

    // 'scan_file mean a the loop is labeled as scan

   'scan_file: while start_index < text.len() { // while start index isnt outside of file (keep track of the current position within the file)


    //     // LOT OF FIXES NEEDED THIS WAS WRITTEN EXTREMELY POORLY AND VERY LATE AT NIGHT FINISHED AT 3:12 AM

    //     // start of a defining block ? 

    //     if let Some(keyword) = ["fn", "impl", "struct"] 
    //         .iter()
    //         .find(|keyword| text[start_index..].starts_with(**keyword)) {

    //             let mut end = start_index + keyword.len();

    //             let name_colour = hex_to_colour("#684656")
    //                 .unwrap_or(default_colour); // replace with colouring from the json

    //             let keyword_colour = keywords
    //                 .and_then(|map| map.get(*keyword))
    //                 .and_then(|hex| hex_to_colour(hex))
    //                 .unwrap_or(default_colour);

    //             job.append(&text[start_index..end], 0.0, egui::TextFormat {
    //                 font_id: font.clone(),
    //                 color: keyword_colour,
    //                 ..Default::default() 
    //             });

    //             start_index = end;

    //             end = text[start_index..]
    //                 .find("{")
    //                 .map(|i| start_index + i)
    //                 .unwrap_or(text.len()); // block never ends

    //             let name = &text[start_index..end];

    //             job.append(name, 0.0, egui::TextFormat {
    //                 font_id: font.clone(),
    //                 color: name_colour,
    //                 ..Default::default()
    //             });

    //             start_index = end;
    //             continue;

    //         }

    //     // are we at a comment or not (make this stuff apart of the json)

    //     if text[start_index..].starts_with("//") { // replace // with the stored comment identifier

    //         let end = text[start_index..] // get the index the comment ends at (lastest new line)
    //             .find("\n")
    //             .map(|i| start_index + i) // advance current position
    //             .unwrap_or(text.len()); // comment never ends

    //         let comment = &text[start_index..end]; // borrowed because we take the slice of the text instead of peeking at it like we do above

    //         let comment_colour = hex_to_colour("#507a5d")
    //             .unwrap_or(default_colour);
            

    //         job.append(comment, 0.0, egui::TextFormat {
    //             font_id: font.clone(),
    //             color: comment_colour,
    //             ..Default::default()
    //         });

    //         start_index = end;

    //         continue;

    //     }

    //     let is_whitespace = text[start_index..] // are we at a blank space or not
    //         .chars()
    //         .next()
    //         .unwrap()
    //         .is_whitespace();

    //     let mut end = start_index;

    //     for (i, c) in text[start_index..].char_indices() { // loop over the current group of text

    //         if c.is_whitespace() != is_whitespace { // if the group ends then break
    //             break;
    //         }

    //         end = start_index + i + c.len_utf8();

 
    //     }

    //     let token = &text[start_index..end]; // grab the group of letters we found above

    //     let colour = keywords // get the colour it should be
    //         .and_then(|map| map.get(token))
    //         .and_then(|hex| hex_to_colour(hex))
    //         .unwrap_or(default_colour);


    //     job.append( // make it the colour it should be
    //         token, 0.0, egui::TextFormat {
    //             font_id: font.clone(),
    //             color: colour,
    //             ..Default::default()
    //         });

    //     start_index = end;

        // second edition for the code

        // first do comments and definitions (comments beneath and then function below that)

        // check if the user wants the custom colours to override the naming and defining colours

        // general structure
        // - walk through all the text given until the end done with the loop this comment sits in
        // - clump words toghether to avoid losing spaces check those words for our categoric signs such as // or declerations
        // - if comments or delcators are found
            // - check the override flag
            // - check for the custom words and add them seperately
        // - if not
            // - add the comment or declarator witht the config properties

        // optimisation will allow the reading of entire slices that dont require different colouring instead of appending word after word

        
        let is_whitespace = text[start_index..] // are we at a blank space or not
            .chars()
            .next()
            .unwrap()
            .is_whitespace();

        let mut end = text.len(); // initlialise end variable (text.len incase the end of the file is reached before the word ends)

        for (offset, char) in text[start_index..].char_indices() { // loop through each character in the text

            if char.is_whitespace() != is_whitespace { // if the end of the group of chars (mortals call them words)
                
                end = start_index + offset;
                break;    

            }

        }

        let word = &text[start_index..end]; // word to inspect if not changes are needed keep going until they are

        let identifiers = language_config
            .and_then(|identifiers| identifiers.get("identifiers"));

        // inspect the word

        // check for any identifiers inside the word

        if let Some(identifiers) = identifiers { // check if the word is an identifier

            for (key, value) in identifiers { // key is type of identifier (what is it) value is the text that identifies that type

                if word.starts_with(value) { // handle the type of identifier


                    match key.as_str() { // which identifier did we find
                        "comment" => { // look for the next \n making sure all words with custom colouring are handled
                            
                            let new_line_pos = text[start_index..]
                                .find("\n")
                                .map(|i| start_index + i) // the actual index of the end (calculated using the start index and the offset from that char)
                                .unwrap_or(text.len());

                            let comment_colours = language_config // the colour config for comments
                                .and_then(|comments| comments.get("comments"));


                            let indicator_end = start_index + value.len(); // move past the indicator we found to the actual text of the comment

                            let comment_text = &text[indicator_end..new_line_pos];
                            let comment_indicator = value; // the identifier we found

                            // STILL NEEDS CUSTOM COLOUR HANDLING

                            if unappended_start < start_index {
                                job.append(&text[unappended_start..start_index], 0.0, egui::TextFormat {
                                    font_id: font.clone(),
                                    color: default_colour,
                                    ..Default::default()
                                });
                            }

                            if overide_custom {



                            } else {

                                job.append(comment_indicator, 0.0, egui::TextFormat { // add the indicator
                                    font_id: font.clone(),
                                    color: comment_colours
                                        .and_then(|indicator_colour| indicator_colour.get("indicator-colour"))
                                        .and_then(|hex| hex_to_colour(hex))
                                        .unwrap_or(default_colour),
                                    ..Default::default() 
                                });

                            

                                job.append(comment_text, 0.0, egui::TextFormat { // add the text
                                    font_id: font.clone(),
                                    color: comment_colours
                                        .and_then(|text_colour| text_colour.get("text-colour"))
                                        .and_then(|hex| hex_to_colour(hex))
                                        .unwrap_or(default_colour),
                                    ..Default::default()
                                });

                            }   

                            start_index = new_line_pos;
                            unappended_start = new_line_pos;
                            continue 'scan_file;


                        },

                        "function" => { // needs to work with the comment code because comments can be inside the arguement parts (this needs to be fixed but isnt critical)
                            let name_end = text[start_index..] // get the spot where the name ends
                                .find("(")
                                .map(|offset| start_index + offset)
                                .unwrap_or(text.len());
                            
                            let indicator_end = start_index + value.len(); // where the indicator ends

                            let arguement_end = text[name_end..] // where the arguements end
                                .find(")")
                                .map(|offset| name_end + offset + 1)
                                .unwrap_or(text.len());

                            let indicator = value;
                            let name_text = &text[indicator_end..name_end]; // the name being coloured
                            let arguement_text = &text[name_end..arguement_end]; // the arguements for the function

                            let function_colours = language_config
                                .and_then(|colours| colours.get("names"));

                            // flush the unappened slice

                            if unappended_start < start_index {

                                job.append(&text[unappended_start..start_index], 0.0, egui::TextFormat {
                                    font_id: font.clone(),
                                    color: default_colour,
                                    ..Default::default()
                                });

                            }

                            // add the colourful stuffies :)

                            job.append(indicator, 0.0, egui::TextFormat {

                                font_id: font.clone(),
                                color: function_colours
                                    .and_then(|id_colour| id_colour.get("definer-colour"))
                                    .and_then(|hex| hex_to_colour(hex))
                                    .unwrap_or(default_colour),
                                ..Default::default()

                            });

                            job.append(name_text, 0.0, egui::TextFormat {
                                font_id: font.clone(),
                                color: function_colours
                                    .and_then(|name_colour| name_colour.get("name-colour"))
                                    .and_then(|hex| hex_to_colour(hex))
                                    .unwrap_or(default_colour),
                                ..Default::default()
                            });

                            job.append(arguement_text, 0.0, egui::TextFormat {
                                font_id: font.clone(),
                                color: function_colours
                                    .and_then(|arg_colour| arg_colour.get("arguements-colour"))
                                    .and_then(|hex| hex_to_colour(hex))
                                    .unwrap_or(default_colour),
                                ..Default::default()
                            });

                            start_index = arguement_end;
                            unappended_start = arguement_end;
                            continue 'scan_file;

                        }

                        "string" => { // value is a quote

                            let string_colours = language_config
                                .and_then(|string_colours| string_colours.get("string"));

                            let indicator_end = start_index + value.len(); // move past the first indicator

                            let string_end = text[indicator_end..]
                                .find(value)
                                .map(|offset| indicator_end + offset); // keep this as an option for the end thing 

                            let text_end = string_end.unwrap_or(text.len());

                            let string_text = &text[indicator_end..text_end];

                            if unappended_start < start_index { // add the unappened stuff if the unappened start is behind

                                job.append(&text[unappended_start..start_index], 0.0, egui::TextFormat {

                                    font_id: font.clone(),
                                    color: default_colour,
                                    ..Default::default()

                                });

                            }

                            job.append(value, 0.0, egui::TextFormat {

                                font_id: font.clone(),
                                color: string_colours
                                    .and_then(|indicator_colour| indicator_colour.get("indicator-colour"))
                                    .and_then(|hex| hex_to_colour(hex))
                                    .unwrap_or(default_colour),
                                ..Default::default()

                            }); // add the first opening quote

                            job.append(string_text, 0.0, egui::TextFormat { // add the text for the string

                                font_id: font.clone(),
                                color: string_colours
                                    .and_then(|text_colour| text_colour.get("text-colour"))
                                    .and_then(|hex| hex_to_colour(hex))
                                    .unwrap_or(default_colour),
                                ..Default::default()

                            });

                            let next_start = if let Some(string_end) = string_end {
                                let quote_end = string_end + value.len();
                                job.append(&text[string_end..quote_end], 0.0, egui::TextFormat {
                                    font_id: font.clone(),
                                    color: string_colours
                                        .and_then(|indicator_colour| indicator_colour.get("indicator-colour"))
                                        .and_then(|hex| hex_to_colour(hex))
                                        .unwrap_or(default_colour),
                                    ..Default::default()
                                });
                                quote_end
                            } else {
                                text.len()
                            };

                            start_index = next_start;
                            unappended_start = next_start

                        },

                        _ => {
                            break; // unable to identifiy the type of identifier
                        }
                    }

                }

            }
        }


        // advance position still needed (plain start)


        start_index = end; // advance the current starting position

    }

    if unappended_start < text.len() {
        job.append(&text[unappended_start..], 0.0, egui::TextFormat {
            font_id: font,
            color: default_colour,
            ..Default::default()
        });
    }

    job // return job

}

impl eframe::App for App { 

    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ) {

        if ui.input_mut(|i| i.consume_key(
            egui::Modifiers::CTRL,
            egui::Key::F 
        )) {
            
            self.flip_find(); // open the finder (or close)

        }

        if ui.input_mut(|i| i.consume_key(
            egui::Modifiers::CTRL | egui::Modifiers::SHIFT,
            egui::Key::R
        )) {
            self.refresh_configs(ui.ctx()); // supplied with context for operations like changing the theme

        }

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
                                    self.warn_print(format!("Failed to open file {:?}", error)); // couldnt open file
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

                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    
                    // close button

                    if ui.add(
                        egui::Button::new(
                            egui::RichText::new(self.config.close_button
                                .get("symbol")
                                .map(String::as_str)
                                .unwrap_or("X")
                            ).color(self.config.close_button.get("colour")
                                .and_then(|hex| hex_to_colour(hex))
                                .unwrap_or(hex_to_colour(&self.config.text_colour)
                                    .unwrap_or(ui.visuals().text_color())
                                )
                            )
                            .font(egui::FontId::proportional(
                                self.config.close_button.get("font_size")
                                    .and_then(|size| size.parse::<f32>().ok())
                                    .filter(|size| size.is_finite() && *size > 0.0)
                                    .unwrap_or(16.0),
                            ))

                        )
                            .fill(egui::Color32::TRANSPARENT)
                            .stroke(egui::Stroke::NONE)
                    ).clicked() {
                       ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close); // close the app 
                    }
                    
                    // maximise button

                    let maximised = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false)); // max or not
                    if ui.add(
                        egui::Button::new(
                            egui::RichText::new(self.config.max_button
                                .get("symbol")
                                .map(String::as_str) // convert to a str slice
                                .unwrap_or("□")    
                            ).color(

                                self.config.max_button
                                    .get("colour")
                                    .and_then(|hex| hex_to_colour(hex))
                                    .unwrap_or(hex_to_colour(&self.config.text_colour)
                                        .unwrap_or(ui.visuals().text_color())
                                    )

                            ).font(egui::FontId::proportional(
                                self.config.max_button.get("font_size")
                                    .and_then(|size| size.parse::<f32>().ok())
                                    .filter(|size| size.is_finite() && *size > 0.0)
                                    .unwrap_or(16.0),
                            ))

                        )
                            .fill(egui::Color32::TRANSPARENT)
                            .stroke(egui::Stroke::NONE) 
                    ).clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!maximised)); // flip the state
                    }

                    // minimise button

                    if ui.add(
                        egui::Button::new(
                            egui::RichText::new(
                                self.config.min_button
                                    .get("symbol")
                                    .map(String::as_str)
                                    .unwrap_or("-")
                            ).color(
                                self.config.min_button
                                    .get("colour")
                                    .and_then(|hex| hex_to_colour(hex))
                                    .unwrap_or(hex_to_colour(&self.config.text_colour)
                                        .unwrap_or(ui.visuals().text_color())
                                    )   
                            ).font(egui::FontId::proportional(
                                self.config.close_button.get("font_size")
                                    .and_then(|size| size.parse::<f32>().ok())
                                    .filter(|size| size.is_finite() && *size > 0.0)
                                    .unwrap_or(16.0),
                            ))
                        )
                            .fill(egui::Color32::TRANSPARENT)
                            .stroke(egui::Stroke::NONE)
                    ).clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }

                    // drag area in the middle

                    let drag_area = ui.allocate_response( // in the middle because it is placed after the buttons which are placed in order from right to left
                        ui.available_size(),
                        egui::Sense::drag()
                    );

                    if drag_area.drag_started_by(egui::PointerButton::Primary) {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }

                })



            });
        });

        

        if self.bottom_panel.visible {

            egui::Panel::bottom("terminal_area")
                .resizable(self.config.bottom_panel_resizable)
                .min_size(self.config.bottom_panel_height)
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

                        egui::ScrollArea::both()
                            .show(ui, |ui| {

                        ui.visuals_mut().text_edit_bg_color =
                                hex_to_colour(&self.config.terminal_area_colour); // set the custom colour for the text edit
                        
                        ui.add(
                                egui::TextEdit::multiline(
                                    
                                    self.info.bottom_panel_text.get_mut(key)
                                        .expect("Unable to get stored text for bottom panel")

                                ).min_size(ui.available_size())
                                .interactive(match key {
                                    "terminal" => {true},
                                    "warning" => {false},
                                    "output" => {false},
                                    _ => {false}
                                })
                            )

                        });

                    });

                });

        }

        if self.dir_view.visible == true {

            egui::Panel::left("current_dir")
            .min_size(self.config.directory_width) // remember to document this is MINIMUM size it can go bigger by resizing
            .resizable(self.config.directory_resizable)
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

        egui::CentralPanel::default().show(ui, |ui| { // panel that occupies the space the other panels leave over

            if self.find_open { // should it be open or not?

                let pos = ui.max_rect().right_top() + egui::vec2(-260.0, 12.0); // get the offset from the top right corner to display the area 

                egui::Area::new(egui::Id::new("find_panel"))
                    .fixed_pos(pos)
                    .order(egui::Order::Foreground)
                    .show(ui.ctx(), |ui| {

                        let dropshadow_configs = self.config.find_bar_configs
                            .get("drop_shadow"); // the settings for the drop down menu

                        let colours = self.config.find_bar_configs
                            .get("colours"); // the colours for the panels

                        let border = self.config.find_bar_configs
                            .get("border");

                        let drop_shadow_rgb = dropshadow_configs
                            .and_then(|colours| colours.get("colour"))
                            .and_then(|hex| hex_to_colour(hex))
                            .unwrap_or(ui.visuals().popup_shadow.color);


                        // transperancy shit
                        let alpha = dropshadow_configs
                            .and_then(|size| size.get("transperancy"))
                            .and_then(|size| size.parse::<u8>().ok())
                            .unwrap_or(200);

                        let drop_shadow_colour = egui::Color32::from_rgba_unmultiplied(
                            drop_shadow_rgb.r(),
                            drop_shadow_rgb.g(),
                            drop_shadow_rgb.b(),
                            alpha // the transperancy value
                        );

                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(6))
                            .fill(colours
                                .and_then(|colours| colours.get("panel"))
                                .and_then(|hex| hex_to_colour(hex))
                                .unwrap_or(ui.visuals().panel_fill)    
                            )
                            .stroke(egui::Stroke {
                                width: border
                                    .and_then(|border| border.get("size"))
                                    .and_then(|size| size.parse::<f32>().ok())
                                    .unwrap_or(2.0),
                                 // needs the int parsing
                                color: border
                                    .and_then(|colours| colours.get("colour"))
                                    .and_then(|hex| hex_to_colour(hex))
                                    .unwrap_or(ui.visuals().widgets.active.bg_stroke.color)

                            }).shadow(egui::Shadow {

                                color: drop_shadow_colour,
                                ..ui.visuals().popup_shadow                              

                            })
                            .show(ui, |ui| {

                                ui.horizontal(|ui| {

                                    ui.add(
                                        egui::Label::new("Search : ")
                                    );

                                    ui.add(
                                        egui::TextEdit::singleline( // custom colours need a layoutjob
                                            &mut self.search_query
                                        ).background_color(
                                            colours
                                                .and_then(|search| search.get("search_bar"))
                                                .and_then(|hex| hex_to_colour(hex))
                                                .unwrap_or(ui.visuals().text_edit_bg_color())   
                                        ).text_color(colours
                                            .and_then(|colours| colours.get("text"))
                                            .and_then(|hex| hex_to_colour(hex))
                                            .unwrap_or(hex_to_colour(&self.config.text_colour)
                                                .unwrap_or(ui.visuals().text_color())
                                            )
                                        )
                                    )
                                });


                            })

                    });

            }

            ui.vertical(|ui| {


                ui.horizontal(|ui| {

                    let open_paths: Vec<PathBuf> = self.loaded_files.keys().cloned().collect(); // get a list of the keys but have them as owned to avoid borrowing issues in the loop

                    for p in open_paths { // loop through the files that are currently loaded (loaded contains file path and file contents)

                        let Some(name) = p.file_name().map(|name| {
                            name.to_string_lossy().into_owned()
                        }) else {
                            continue;
                        };

                        let active = Some(&p) == self.current_path.as_ref(); // is this the open file (p borrowed so ownership doesnt leave p and can be used later on)

                        let fill = if active {
                            ui.visuals().widgets.active.bg_fill
                        } else {
                            ui.visuals().widgets.inactive.bg_fill
                        };

                        let stroke = if active {
                            ui.visuals().widgets.active.bg_stroke
                        } else {
                            ui.visuals().widgets.inactive.bg_stroke
                        };

                        egui::Frame::new() // make a new frame for each of the files currently loaded
                            .fill(fill)
                            .stroke(stroke)
                            .inner_margin(egui::Margin::same(4))
                            .corner_radius(4)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {

                                    let height = ui.spacing().interact_size.y;

                                    if ui.add_sized(
                                        [112.0, height],
                                        egui::Button::selectable(active, &name) // name is borrowed otherwise it is lost
                                    ).clicked() {

                                        // switch the file opened

                                        if let Some(content) = self.loaded_files.get_mut(&p) { // borrow p so its ownership isnt lost
                                            self.info.memo_text = content.to_owned();
                                        }

                                        self.info.heading = Some(name.clone()); // cloned because heading expects an owned string and ownership needs to stay in loop
                                        self.current_path = Some(p.clone()); // cloned so that it can be used to remove the file in the code below

                                    }

                                    if ui.add(

                                        egui::Button::new("x")
                                            .fill(egui::Color32::TRANSPARENT)
                                            .stroke(egui::Stroke::NONE)

                                    ).clicked() {
                                        
                                        // remove loaded file

                                        self.loaded_files.remove(&p);
                                        self.current_path = None;
                                        self.info.memo_text.clear();
                                        self.info.heading = None;

                                    }

                                })
                            });

                    }

                });

                self.info.ui(ui, &self.config, self.current_path.as_deref()); // text edit and number indexing ui, aswell as the current working path 

            });
            
        });



    }
}

impl App {

    fn flip_find(&mut self) {

        self.find_open = !self.find_open; // make the search bar open

    }

    // to add colour printing I need a layouter for the text edit aswell as making it read only for specific tabs (read only is done)

    fn _output_print(&mut self, text: String) {

        if let Some(value) = self.info.bottom_panel_text.get_mut("output") {

            value.push_str(&format!("\n{text}"));

        } else {

            self.info.bottom_panel_text.insert("warning".to_string(), text);

        }

    }

    fn warn_print(&mut self, text: String) {

        if let Some(value) = self.info.bottom_panel_text.get_mut("warning") {

            value.push_str(&format!("\n{text}")); // add the new warning to the currently existing warnings

        } else {
            self.info.bottom_panel_text.insert("warning".to_string(), text); // insert the key if it doesnt exist
        }

    }

    fn refresh_configs(&mut self, ctx: &egui::Context) {

        let Some(config_path) = self.current_dir // look in the current directory for a config file
            .as_ref()
            .map(|dir| dir.join(&CONFIG_NAME))
        else { // if no directory is open 

            self.warn_print("No directory open".to_string());
            return;

        };

        match fs::read_to_string(config_path) {

            Ok(contents) => {

                match serde_json::from_str::<UserConfig>(&contents) { 
                    Ok(config) => { // succesfully loaded the config
                        self.config = config;
                        self._output_print(format!("Refreshed Config Styling"));

                        // change things like theme

                        let mut visuals = match self.config.theme.as_str() { // create visuals since panel colour is apart of the theme and needs to be used for background colour
                            "dark" => egui::Visuals::dark(),
                            "light" => egui::Visuals::light(),
                            _ => egui::Visuals::dark(),
                        };

                        if let Some(colour) = hex_to_colour(&self.config.background_colour) {
                            visuals.panel_fill = colour;
                        }

                        if let Some(accent) = hex_to_colour(&self.config.accent_colour) {
                            visuals.selection.bg_fill = accent;

                            visuals.widgets.active.bg_fill = accent;
                            visuals.widgets.hovered.bg_fill = accent;
                            if self.config.accent_overides_folder { // user wants the overide
                                visuals.widgets.open.bg_fill = accent;
                            } 
                        }

                        self.dir_view.visible = self.config.directory_visible; // is directory visible by default or hidden by default
                        self.bottom_panel.visible = self.config.bottom_panel_visible; // is bottom panel hidden or visible by default
                        self.bottom_panel.selected_tab = match self.config.default_bottom_tab.as_str() {
                            "terminal" => BottomPanel::Terminal,
                            "output" => BottomPanel::Output,
                            "warning" => BottomPanel::Warnings,
                            _ => BottomPanel::Terminal,
                        };
                    
                        ctx.set_visuals(visuals); // apply the custom theme created above with the edited versions of the defaults

                    }

                    Err(error) => {

                        self.warn_print(format!("Resorting to default due to\n    -{:?}", error));

                    }
                }

            }

            Err(error) => {

                self.warn_print(format!("Returning to defaults due to\n    -{:?}", error));

            }

        }

    }

    fn save_file(&mut self) {
        if let Some(path) = &self.current_path {
            match std::fs::write(path, &self.info.memo_text) { // write the current contents of memo text into the file
                Ok(()) => { // not an error
                    self.loaded_files
                        .insert(path.clone(), self.info.memo_text.clone()); // make the stored text match the file text
                    self._output_print(format!("Saved {:?}", path));
                }
                Err(error) => { // uh oh an error
                    self.warn_print(format!("Failed to save {:?}: {:?}", path, error));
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

    fn ui(&mut self, ui: &mut egui::Ui, config: &UserConfig, currentpath: Option<&Path>) {
        let Self { memo_text, heading, bottom_panel_text: _ } = self; // gives mutable refrences to memo text and heading\

        let extension = currentpath
            .and_then(|path| path.extension())
            .map(|ext| format!(".{}", ext.to_string_lossy()));

        let keywords = extension
            .as_ref()
            .and_then(|ext| config.languages.get(ext));

        let mut layouter = |ui: &egui::Ui, // ensure there is no text wrapping in the text edit
                                            text:&dyn egui::TextBuffer,
                                            _wrap_width: f32| -> std::sync::Arc<egui::Galley> {
            // let mut job = egui::text::LayoutJob::simple(

            //     text.as_str().to_owned(), // text to use 

            //     egui::FontId::monospace(config.font_size), // font being used

            //     hex_to_colour(&config.text_colour)
            //         .unwrap_or(ui.visuals().text_color()), // custom colour or default colour

            //     f32::INFINITY // wrap width
            // );

            let job = syntax_highlighting(
                text.as_str(),
                keywords,
                hex_to_colour(&config.text_colour)
                    .unwrap_or(ui.visuals().text_color()),
                config.font_size,
                config.custom_highlight_override
            );
                    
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

                    let font_id = egui::FontId::monospace(config.font_size);

                    let line_heights = ui.fonts_mut(|fonts| { // get the height of each row so that line indexes match
                        fonts.row_height(&font_id)
                    });

                    // println!("{:?}", line_heights); // debug

                    let total_lines = memo_text.lines().count().max(1);

                    let line_index_width = config.line_number_width; // size of the line index gutter

                    let first_line = ((viewport.min.y / line_heights).floor() as usize)
                        .min(total_lines); // top of screen y divided by line heights (min.y is the y is the lowest y for the viewport and max.y is the biggest y)

                    let last_line = ((viewport.max.y / line_heights).ceil() as usize)
                        .min(total_lines); // bottom of screen y divided by line heights (ceil and floor to include very last and very first lines even if only slightly visible)

                    // .min is an upper limit if the calculation exceeds total lines it returns total lines and .max is a lower limit it returns the smaller of the two (dumbass naming)

                    let _lines_visible = last_line - first_line; // simplify into a variable possibly useful later on

                    if config.show_line_numbers {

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
                    }

                    ui.visuals_mut().text_edit_bg_color = 
                        hex_to_colour(&config.editor_colour); // set the custom editor colour

                    ui.add(
                        egui::TextEdit::multiline(memo_text) // use ::show eventually for galley
                            .font(egui::FontId::monospace(config.font_size))
                            //.desired_width(f32::INFINITY) // set the desired width to undefined (any width is fine)
                            .code_editor() // for tab spacing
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
        
            let colour = app.config.file_colours
                .get(&name)
                .and_then(|hex| hex_to_colour(hex))
                .unwrap_or(hex_to_colour(&app.config.text_colour)
                    .unwrap_or(ui.visuals().text_color())
                );

            if ui.selectable_label(
                app.current_path.as_ref() == Some(p),
                egui::RichText::new(
                    &name
                ).color(colour),
            ).clicked() {

                match fs::read_to_string(p) {

                    Ok(content) => {


                        // set content heading and current path to the correct values
                        app.loaded_files.insert(p.clone(), content.clone()); //  file to the loaded files for quick nav
                        app.info.memo_text = content;
                        app.info.heading = Some(name);
                        app.current_path = Some(p.clone());

                    }

                    Err(error) => {

                        app.warn_print(format!("Couldnt read file {:?} error {:?} occured", p, error));

                    }

                }

            }

        } else if p.is_dir() && !app.config.ignored_folders.contains(&name) { // path is a dir

            let colour = app.config.folder_colours
                .get(&name) // get the current folder name and check what colour it should be
                .and_then(|hex| hex_to_colour(hex)) // turn the stored hex into a color32 if the previous operations worked
                .unwrap_or(ui.visuals().text_color());
            
            egui::CollapsingHeader::new(
                egui::RichText::new(
                    &name
                ).color(colour)
                
            )
                .default_open(
                    app.config.auto_expand_folders.contains(&name)
                )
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
            .with_title("Zip")
            .with_decorations(false),

        ..Default::default()
    };

    eframe::run_native(
        "Zip",
        options,
        Box::new(|cc| {
            
            let config = UserConfig::default();

            match config.theme.as_str() {
                "dark" => cc.egui_ctx.set_visuals(egui::Visuals::dark()),
                "light" => cc.egui_ctx.set_visuals(egui::Visuals::light()),
                _ => cc.egui_ctx.set_visuals(egui::Visuals::dark()),
            }

            Ok(Box::new(App {
                search_query: String::new(),
                loaded_files: HashMap::new(),
                find_open: false,
                info: Info {
                    memo_text: String::new(),
                    heading: None,
                    bottom_panel_text: HashMap::from([ // text for each of the menus in the bottom panel

                        (String::from("terminal"), String::new()),
                        (String::from("output"), String::new()),
                        (String::from("warning"), String::new())
                        

                    ]),
                },

                config: UserConfig::default(),

                bottom_panel: BottomTab {
                    selected_tab: Terminal,
                    visible: true
                },

                dir_view: DirectoryView { visible: true },

                current_path: None,
                current_dir: None,
                files_in_root: Vec::new(),
            }))
        }),
    )
}
