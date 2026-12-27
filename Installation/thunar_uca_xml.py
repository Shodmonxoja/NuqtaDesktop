import os
import sys
import xml.etree.ElementTree as ET

uca_path, name, icon_path, exe, unique_id = sys.argv[1:]

if os.path.exists(uca_path):
    tree = ET.parse(uca_path)
    root = tree.getroot()
else:
    root = ET.Element("actions")
    tree = ET.ElementTree(root)

for existing in list(root.findall("action")):
    name_el = existing.find("name")
    if name_el is not None and (name_el.text or "").strip() == name:
        root.remove(existing)

action = ET.SubElement(root, "action")
ET.SubElement(action, "icon").text = icon_path
ET.SubElement(action, "name").text = name
ET.SubElement(action, "submenu").text = ""
ET.SubElement(action, "unique-id").text = unique_id
ET.SubElement(action, "command").text = f'"{exe}" %f'
ET.SubElement(action, "description").text = ""
ET.SubElement(action, "range").text = "*"
ET.SubElement(action, "patterns").text = "*"
ET.SubElement(action, "other-files").text = ""
ET.SubElement(action, "text-files").text = ""
ET.SubElement(action, "image-files").text = ""
ET.SubElement(action, "audio-files").text = ""
ET.SubElement(action, "video-files").text = ""

ET.indent(tree, space="  ")
tree.write(uca_path, encoding="UTF-8", xml_declaration=True)
