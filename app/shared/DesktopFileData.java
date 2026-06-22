package app.shared;

public class DesktopFileData {

    public String name, execPath, iconPath, type_, category, comment_;

    private DesktopFileData(Builder builder){
        this.name = builder.name;
        this.execPath = builder.execPath;
        this.iconPath = builder.iconPath;
        this.type_ = builder.type_;
        this.category = builder.category;
        this.comment_ = builder.comment_;
    }

    public static class Builder {
        String name, execPath; //required (kerakli)
        String iconPath = null;
        String type_ = null;
        String category = null;
        String comment_ = null;

        public Builder(String name, String execPath){
            this.name = name;
            this.execPath = execPath;
        }

        public Builder iconPath(String iconPath){
            this.iconPath = iconPath;
            return this;
        }
        public Builder type_(String type_){
            this.type_ = type_;
            return this;
        }
        public Builder category(String category){
            this.category = category;
            return this;
        }

        public Builder comment_(String comment_){
            this.comment_ = comment_;
            return this;
        }

        public DesktopFileData build(){
            return new DesktopFileData(this);
        }
    }
}
