package app;

import app.ui.UserInterface;

// import app.shared.DesktopFileData;
// import app.desktopfilecreator.*;
// import app.infocollector.*;
// import app.terminalcoms.*;

public class Main {
    public static void main(String args[]){
        // DesktopFileData data = InfoCollector.storeData();
        // DesktopFileCreator.createDesktopFile(data, "./test");
        UserInterface.runGUI();
    }
}
