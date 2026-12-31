"""Apply reviewed Android App host changes to the Tauri generated template."""
from pathlib import Path
import shutil
import xml.etree.ElementTree as ET
root = Path(__file__).resolve().parents[1]
app = root / "src-tauri/gen/android/app"
matches = list((app / "src/main").rglob("MainActivity.kt"))
assert len(matches) == 1, f"Unknown generated MainActivity layout: {matches}"
shutil.copyfile(root / "android/MainActivity.kt", matches[0])
manifest = app / "src/main/AndroidManifest.xml"
ET.register_namespace("android", "http://schemas.android.com/apk/res/android")
a = "{http://schemas.android.com/apk/res/android}"
tree = ET.parse(manifest)
application = tree.getroot().find("application")
assert application is not None
application.set(a + "allowBackup", "false")
application.set(a + "fullBackupContent", "false")
activity = application.find("activity")
assert activity is not None
activity.set(a + "windowSoftInputMode", "adjustResize")
configs = activity.attrib.get(a + "configChanges", "").split("|")
activity.set(a + "configChanges", "|".join(dict.fromkeys(configs + ["fontScale", "density", "layoutDirection"])))
tree.write(manifest, encoding="utf-8", xml_declaration=True)
libs = app / "libs"
libs.mkdir(exist_ok=True)
shutil.copyfile(root.parent / "android-bridge/android/libs/libbox.aar", libs / "libbox.aar")
gradle = app / "build.gradle.kts"
source = gradle.read_text()
# Tauri 2.13.1 template targets API 37 before the public stable SDK
# repository offers it. Its own Android library uses API 36.
# Our code uses documented APIs present by 34, pin build/target to 36.
source = source.replace("compileSdk = 37", "compileSdk = 36").replace("targetSdk = 37", "targetSdk = 36")
gradle.write_text(source)
with gradle.open("a") as f:
    f.write('\ndependencies { implementation(files("libs/libbox.aar")) }\n')
