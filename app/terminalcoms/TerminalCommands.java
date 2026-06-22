package app.terminalcoms;

public class TerminalCommands {
    public static String getApplicationDir(){
        return System.getProperty("user.home") + "/.local/share/applications/";
    }

    public static String getDesktopDir(){
        return System.getProperty("user.home") + "/Desktop/";
    }

    public static void mkdir(String dir, String option){
        String[] command = {
            "mkdir",
            option,
            dir
        };
        try{
            ProcessBuilder processBuilder = new ProcessBuilder(command);
            Process process = processBuilder.start();
            int exitCode = process.waitFor();
            System.out.println("Exit code: " + exitCode);
        }catch(Exception e){
            e.printStackTrace();
        }
    }
}
