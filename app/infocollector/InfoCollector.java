package app.infocollector;

import app.shared.*;

public class InfoCollector {
    public static DesktopFileData storeData(){
        return new DesktopFileData.Builder("example", "examplePath").iconPath("exampleIconPath").build();
    }
}
