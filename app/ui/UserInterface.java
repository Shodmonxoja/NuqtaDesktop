package app.ui;

import javax.swing.ImageIcon;
import java.awt.Image;
import javax.swing.JButton;
import javax.swing.JFrame;
import javax.swing.JLabel;
import javax.swing.JMenu;
import javax.swing.JMenuBar;
import javax.swing.JMenuItem;
import javax.swing.JPanel;
import java.awt.BorderLayout;
import java.awt.Color;
import java.awt.Dimension;
import java.awt.FlowLayout;

public class UserInterface {
    private static void createAndShowGUI() {
        JFrame frame = new JFrame("NuqtaDesktop");

        frame.setSize(700, 500);
        frame.setDefaultCloseOperation(JFrame.EXIT_ON_CLOSE);
        ImageIcon icon = new ImageIcon("resources/logo.png");
        frame.setIconImage(icon.getImage());
        frame.setLayout(new BorderLayout());

        JMenuBar menuBar = new JMenuBar();
        //Menus
        JMenu filesMenu = new JMenu("Files");
        JMenu aboutMenu = new JMenu("About");

        //Menu items
            //Files
        JMenuItem registerProgram = new JMenuItem("Register program...");
        JMenuItem createDesktopFileOf = new JMenuItem("Create .desktop file of...");
        JMenuItem settings = new JMenuItem("Settings");
        JMenuItem exitMenuItem = new JMenuItem("Exit");

        exitMenuItem.addActionListener(e -> frame.dispose());

        filesMenu.add(registerProgram);
        filesMenu.add(createDesktopFileOf);
        filesMenu.addSeparator();
        filesMenu.add(settings);
        filesMenu.addSeparator();
        filesMenu.add(exitMenuItem);

            //About
        JMenuItem developersWebsite = new JMenuItem("Developer's website...");
        JMenuItem donaMenuItem = new JMenuItem("Donate...");

        aboutMenu.add(developersWebsite);
        aboutMenu.add(donaMenuItem);

        menuBar.add(filesMenu);
        menuBar.add(aboutMenu);

        //TopBar
        JPanel topBar = new JPanel();
        topBar.setPreferredSize(new Dimension(75, 100));
        topBar.setBackground(Color.BLUE);
        topBar.setLayout(new FlowLayout(FlowLayout.LEFT));

            //items
        JButton registerProgrambtn = new JButton("Register Program");
        registerProgrambtn.setFocusable(false);
        Image scaledImage = new ImageIcon("resources/regiesterbuttonlogo.png").getImage().getScaledInstance(61, 50, Image.SCALE_SMOOTH);
        ImageIcon rpbIcon = new ImageIcon(scaledImage);
        registerProgrambtn.setIcon(rpbIcon);
        registerProgrambtn.setHorizontalTextPosition(JButton.CENTER);
        registerProgrambtn.setVerticalTextPosition(JButton.BOTTOM);
        JButton createDesktopFileOfbtn = new JButton("Create .desktop file of");
        createDesktopFileOfbtn.setFocusable(false);
        scaledImage = new ImageIcon("resources/createdesktopicon.png").getImage().getScaledInstance(61, 50, Image.SCALE_SMOOTH);
        ImageIcon cdfIcon = new ImageIcon(scaledImage);
        createDesktopFileOfbtn.setIcon(cdfIcon);
        createDesktopFileOfbtn.setHorizontalTextPosition(JButton.CENTER);
        createDesktopFileOfbtn.setVerticalTextPosition(JButton.BOTTOM);
        JButton addIconBtn = new JButton("Add Icon");
        addIconBtn.setFocusable(false);
        addIconBtn.setEnabled(false);

        registerProgrambtn.addActionListener(e -> addIconBtn.setEnabled(true));

        topBar.add(registerProgrambtn);
        topBar.add(createDesktopFileOfbtn);
        topBar.add(addIconBtn);
        
        frame.add(topBar, BorderLayout.NORTH);

        frame.setJMenuBar(menuBar);

        frame.setVisible(true);
    }

    public static void runGUI(){
        javax.swing.SwingUtilities.invokeLater(new Runnable() {
            public void run() {
                createAndShowGUI();
            }
        });
    }
}
