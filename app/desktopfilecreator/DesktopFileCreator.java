package app.desktopfilecreator;

import java.io.File;
import java.io.FileWriter;
import java.io.IOException;
import app.shared.*;

public class DesktopFileCreator {
    public static void createDesktopFile(DesktopFileData desktopFileData, String destination){
        String data = generateContent(desktopFileData);
        try{
            File outputFile = new File(destination+desktopFileData.name+".desktop");
            FileWriter writer = new FileWriter(outputFile);
            writer.write(data);
            writer.close();
        }catch(IOException e){
            e.printStackTrace();
        }
    }

    static String generateContent(DesktopFileData data){
        String output = "[Desktop Entry]\n" +
                        "Name=" + data.name + "\n" +
                        "Exec=" + data.execPath + "\n";    
        if(data.iconPath!=null)output += "Icon=" + data.iconPath + "\n";
        if(data.type_!=null)output += "Type=" + data.type_ + "\n";
        if(data.category!=null)output += "Categories" + data.category + "\n";
        if(data.comment_!=null)output += "Comment=" + data.comment_ + "\n";
        return output;
    }
}
