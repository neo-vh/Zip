# Zip
small rust based code editor for smaller projects

***

## Purpose

this was created as a way for me to both learn rust and create an editor thats lighter than vs code 
by adding only the important stuff

***This will probably be pretty shit***

***

## Important Shortcuts for the Editor

there are a few shortcuts that are incredibly important to being able to actually use the editor these are

- open/close directory view
     - ctrl+d

- open/close terminal area
     - ctrl+t

- save the current file
     - ctrl+s

- refresh your config
     - ctrl+shift+r

## What configs are available

in order to avoid having a massive config system for colours and themes inside the app you can add everything you want to change to a file titles "zip_config.json" in the root of the folder you are working in the fields you can change are as follows (if a field isnt it included it is assumed to be default)

```json
{
  "theme": "dark",
  "text_colour": "#D4D4D4",
  "background_colour": "#1E1E1E",
  "accent_colour": "#4C8BF5",
  "font_size": 14.0,

  "show_line_numbers": true,
  "line_number_width": 45.0,
  "word_wrap": false,
  "tab_size": 4,
  "syntax_highlighting": true,

  "directory_visible": true,
  "directory_width": 200.0,
  "auto_expand_folders": [
    "src"
  ],
  "ignored_folders": [
    ".git",
    "target"
  ],
  "folder_colours": {
    "src": "#146414",
    "dist": "#141464",
    ".git": "#641414",
    "target": "#141464"
  },
  "file_colours": {},

  "bottom_panel_visible": true,
  "bottom_panel_height": 180.0,
  "default_bottom_tab": "terminal",

  "window_width": 400.0,
  "window_height": 300.0
}
```

But do remember these are slowly still being implemented as I had everything set up before remembering this feature was needed so some things may not work

***