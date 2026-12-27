pub struct DesktopFile {
  pub name: String,
  pub exec_path: String,
  pub icon_path: String,
  pub comment: Option<String>,
  pub category: Option<String>,
  pub executable_type: ExecutableType
}

impl DesktopFile{
  pub fn to_string(&self) -> String{
    let et_string = match self.executable_type {
      ExecutableType::NOFILE => "",
      ExecutableType::FILE => "%f",
      ExecutableType::FILES => "%F"
    };
    let comment_line = match &self.comment {
      None => "",
      Some(s) => &(format!("Comment={s}"))
    };
    let category_line = match &self.category {
        None => "",
        Some(s) => &(format!("Categories={s}"))
    };
    return format!("[Desktop Entry]\nName={}\nExec={} {}\nIcon={}\nType=Application\n{}\n{}",
      self.name, self.exec_path, et_string, self.icon_path, comment_line, category_line
    );
  }
}

pub enum ExecutableType {
  NOFILE,
  FILE,
  FILES
}
