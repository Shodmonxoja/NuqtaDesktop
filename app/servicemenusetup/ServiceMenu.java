package app.servicemenusetup;

import app.terminalcoms.*;

public class ServiceMenu {
    public static void setForDolphin(){
        String destDir = System.getProperty("user.home")+"/.local/share/kio/servicemenus/";
        TerminalCommands.mkdir(destDir, "-p");
    }
}
