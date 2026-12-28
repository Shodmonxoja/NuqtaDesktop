use gdk::Display;
use gtk::{prelude::*};
use gtk::{gio, gdk, Application, ApplicationWindow, Button, glib,
  Label, Widget, Entry, CheckButton, CssProvider, IconTheme};
use std::env;
use std::cell::{Cell};
use std::rc::Rc;
use crate::models::desktop_file::{self, DesktopFile};

mod operator;
mod models;

const APP_ID: &str = "org.xoja_studio.NuqtaDesktop";

const DEFAULT_IMAGE_RESOURCE: &str = "/org/xoja_studio/NuqtaDesktop/default_icon.png";

fn main() -> glib::ExitCode {
  gio::resources_register_include!("resources.gresource")
          .expect("Failed to register resources");

  let args: Vec<String> = env::args().skip(1).collect();
  let app = Application::builder()
    .application_id(APP_ID)
    .build();
  app.connect_startup(|_| {
    load_css();
    if let Some(display) = gdk::Display::default() {
      let theme = IconTheme::for_display(&display);
      theme.add_resource_path("/org/xoja_studio/NuqtaDesktop");
    }

    gtk::Window::set_default_icon_name("org.xoja_studio.NuqtaDesktop");
  });
  app.connect_activate(move |_app| {
    build_ui(&_app, &args);
  });
  app.run_with_args(&[] as &[&str])
}

fn build_ui(app: &Application, args: &Vec<String>) {
  // Name Row
  let name_label = Label::new(Some("Name*: "));
  name_label.set_width_chars(16);

  let name_input_field = Entry::new();
  name_input_field.set_hexpand(true);
  if !args.is_empty() {
    let tmp = get_name_from_argument_file(&args[0]);
    name_input_field.set_text(tmp);
  }
  let row1_children: Vec<Widget> = vec![name_input_field.clone().upcast()];
  let row1 = centerbox_row(name_label.clone() ,&row1_children);
  row1.set_margin_top(12);
  //Icon Row
  let icon_label = Label::new(Some("Icon*: "));
  icon_label.set_width_chars(16);

  let icon_image = gtk::Image::builder().pixel_size(60).build();
  let icon_path = Rc::new(Cell::new(String::from("")));
  //icon_image.set_from_file(Some(default_image));
  icon_image.set_resource(Some(DEFAULT_IMAGE_RESOURCE));
  let browse_button = Button::builder()
    .label("Choose Icon...")
    .build();
  browse_button.set_valign(gtk::Align::Center);
  browse_button.add_css_class("compact-btn");

  let row2_children: Vec<Widget> = vec![icon_image.clone().upcast(), browse_button.clone().upcast()];
  let row2 = centerbox_row(icon_label.clone(), &row2_children);
  //Executable path row
  let exec_label = Label::new(Some("Executable path*:"));
  exec_label.set_width_chars(16);

  let exec_path_field = Entry::new();
  exec_path_field.set_hexpand(true);
  let exec_browse_button = Button::builder().label("Browse...").build();
  if args.len() > 0 {
    exec_path_field.set_text(&args[0]);
  }
  let row3_children: Vec<Widget> = vec![exec_path_field.clone().upcast(), exec_browse_button.clone().upcast()];
  let row3 = centerbox_row(exec_label.clone(), &row3_children);
  //Category row
  let category_label = Label::new(Some("Category:"));
  category_label.set_width_chars(16);

  let category_field = Entry::new();
  category_field.set_hexpand(true);
  let row4_children: Vec<Widget> = vec![category_field.clone().upcast()];
  let row4 = centerbox_row(category_label.clone(), &row4_children);
  //Comment row
  let comment_label = Label::new(Some("Description:"));
  comment_label.set_width_chars(16);

  let comment_field = Entry::new();
  comment_field.set_hexpand(true);
  let row5_children: Vec<Widget> = vec![comment_field.clone().upcast()];
  let row5 = centerbox_row(comment_label.clone(), &row5_children);
  //Exec_type row
  let et_label = Label::new(Some("Type:"));
  et_label.set_tooltip_text(Some("Does the program open files?"));
  et_label.set_width_chars(16);
  let no_check = CheckButton::with_label("No file");
  let one_check = CheckButton::with_label("1 file (%f)");
  let many_check = CheckButton::with_label("Files/Folder (%F)");
  one_check.set_group(Some(&no_check));
  many_check.set_group(Some(&no_check));
  no_check.set_active(true);

  let row6_children: Vec<Widget> = vec![no_check.clone().upcast(), one_check.clone().upcast(), many_check.clone().upcast()];
  let row6 = centerbox_row(et_label.clone(), &row6_children);
  //Last Row
  let about_button = Button::builder()
    .label("About")
    .margin_start(12)
    .margin_end(12)
    .build();
  let cancel_button = Button::builder()
    .label("Cancel")
    .margin_start(12)
    .margin_end(12)
    .build();
  cancel_button.add_css_class("action-button");
  let submit_button = Button::builder()
    .label("Submit")
    .margin_start(12)
    .margin_end(12)
    .build();
  cancel_button.connect_clicked(glib::clone!(
    #[weak]
    app,
    move |_| {
      app.quit();
    }
  ));

  //mandatory alert dialog
  let mandatory_dialog = gtk::AlertDialog::builder().modal(true)
    .message("Mandatory fields must be filled")
    .detail("Fill the fields with (*) in their names").build();

  submit_button.add_css_class("action-button");
  let last_row = gtk::CenterBox::new();
  last_row.set_hexpand(true);
  let right_side = gtk::Box::new(gtk::Orientation::Horizontal, 8);
  right_side.append(&cancel_button); right_side.append(&submit_button);
  last_row.set_start_widget(Some(&about_button));
  last_row.set_end_widget(Some(&right_side));

  let column_ = gtk::Box::new(gtk::Orientation::Vertical, 8);
  column_.set_margin_top(12);
  column_.set_margin_bottom(12);

  column_.append(&row1);
  column_.append(&row2);
  column_.append(&row3);
  column_.append(&row4);
  column_.append(&row5);
  column_.append(&row6);
  column_.append(&last_row);

  let window = ApplicationWindow::builder()
    .application(app)
    .title("Nuqta Desktop")
    .default_width(450)
    .resizable(false)
    .child(&column_)
    .build();
//about dialog
  {
    let parent = window.clone();
    about_button.connect_clicked(move |_| {
      let about = gtk::AboutDialog::builder()
        .transient_for(&parent)
        .modal(true)
        .logo_icon_name("org.xoja_studio.NuqtaDesktop")
        .program_name("Nuqta Desktop")
        .version("0.1.0")
        .authors(["Xoja Studio https://shodmonxoja.github.io/", "Shodmonkhuja Akbarov <akbarovshodmonxoja@protonmail.com>"])
        .comments("An open source program to help you with registering programs")
        .website("https://shodmonxoja.github.io/")
        .website_label("Developer's Website")
        .license_type(gtk::License::Apache20)
        .build();
      about.present();
    });
  }

  submit_button.connect_clicked(glib::clone!(
    #[weak] no_check, #[weak] one_check, #[weak] many_check,
    #[weak] name_input_field,
    #[strong] icon_path,
    #[weak] exec_path_field,
    #[weak] category_field, #[weak] comment_field,
    #[weak] app,
    #[strong] mandatory_dialog,
    #[weak] window,
    move |_| {
      let tmp_path = icon_path.take();
      icon_path.set(tmp_path.clone());
      if name_input_field.text().trim().is_empty() ||
        tmp_path.trim().is_empty() ||
        exec_path_field.text().trim().is_empty()
      {
        mandatory_dialog.show(Some(&window));
      }else{
        let options = [
          (desktop_file::ExecutableType::NOFILE, no_check),
          (desktop_file::ExecutableType::FILE, one_check),
          (desktop_file::ExecutableType::FILES, many_check),
        ];

        let active_mode = options
          .iter()
          .find(|(_, btn)| btn.is_active())
          .map(|(mode, _)| match mode {
            desktop_file::ExecutableType::NOFILE => desktop_file::ExecutableType::NOFILE,
            desktop_file::ExecutableType::FILE => desktop_file::ExecutableType::FILE,
            desktop_file::ExecutableType::FILES => desktop_file::ExecutableType::FILES,
          });
        let result_desktop_file:  DesktopFile = DesktopFile {
          name: name_input_field.text().to_string(),
          exec_path: exec_path_field.text().to_string(),
          icon_path: tmp_path,
          comment: Some(comment_field.text().to_string()),
          category: Some(category_field.text().to_string()),
          executable_type: active_mode.unwrap_or(desktop_file::ExecutableType::NOFILE)
        };
        let dest_dir = glib::home_dir().join(".local/share/applications/");
        let ep = result_desktop_file.exec_path.clone();
        operator::export_to_desktop_file(result_desktop_file, dest_dir);
        operator::give_execute_permission(ep);
        app.quit();
      }
    }
  ));

  browse_button.connect_clicked(glib::clone!(
    #[weak]
    window,
    #[weak]
    icon_image,
    #[strong]
    icon_path,
    move |_| {
      let (filters, default_filter) = image_file_filters();
      let dialog = gtk::FileDialog::builder()
        .title("Open File")
        .accept_label("Open")
        .filters(&filters)
        .default_filter(&default_filter)
        .build();

      let icon_path = Rc::clone(&icon_path);
      dialog.open(Some(&window), gio::Cancellable::NONE, move |result| {
        if let Ok(file) = result {
          if let Some(path) = file.path() {
            icon_image.set_from_file(Some(path.as_path()));
            if let Some(val_str) = path.to_str() {
              icon_path.set(String::from(val_str));
            }
          }
        }
      });
    }
  ));
  exec_browse_button.connect_clicked(glib::clone!(
    #[weak]
    window,
    #[weak]
    exec_path_field,
    #[weak]name_input_field,
    move |_| {
      let dialog = gtk::FileDialog::builder()
        .title("Open File")
        .accept_label("Open")
        .build();

      dialog.open(Some(&window), gio::Cancellable::NONE, move |result| {
        if let Ok(file) = result {
          if let Some(path) = file.path() {
            if let Some(path_str) = path.to_str(){
              exec_path_field.set_text(path_str);
              if name_input_field.text().trim().is_empty() {
                let a = get_name_from_argument_file(path_str);
                name_input_field.set_text(a);
              }
            }
          }
        }
      });
    }
  ));

  window.present();
}

fn load_css() {
  let provider = CssProvider::new();
  provider.load_from_string(include_str!("styles.css"));

  gtk::style_context_add_provider_for_display(
      &Display::default().expect("Could not connect to a display."),
      &provider,
      gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
  );
}

fn create_row(children: &[Widget]) -> gtk::Box {
  let layout = gtk::Box::new(gtk::Orientation::Horizontal, 12);
  layout.set_margin_end(12);
  layout.set_margin_start(12);
  for child in children{
    layout.append(child);
  }

  return layout;
}

fn centerbox_row(label: Label, others: &[Widget]) -> gtk::CenterBox {
  let o_row = create_row(others);
  let output = gtk::CenterBox::new();
  output.set_hexpand(true);
  output.set_start_widget(Some(&label));
  output.set_end_widget(Some(&o_row));
  output.set_margin_start(12);
  output.set_margin_end(12);
  return output;
}

fn image_file_filters() -> (gio::ListStore, gtk::FileFilter) {
    let text_filter = gtk::FileFilter::new();
    text_filter.set_name(Some("Image files"));
    for ext in ["png", "jpg", "jpeg", "svg"] {
        text_filter.add_suffix(ext); //
    }

    let all_filter = gtk::FileFilter::new();
    all_filter.set_name(Some("All Files"));
    all_filter.add_pattern("*");

    let filters = gio::ListStore::new::<gtk::FileFilter>(); //
    filters.append(&text_filter);
    filters.append(&all_filter);

    (filters, text_filter)
}

fn get_name_from_argument_file(file_path: &str) -> &str{
  let i:Vec<&str> = file_path.split("/").collect();
  let j:Vec<&str> = i[i.len()-1].split(".").collect();
  return j[0];
}
