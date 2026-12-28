# Tesseract and Leptonica look these classes, fields and methods up by name from C++: renamed or removed, reading a photo
# crashes, and only in the release build. The Flutter plugin picks this file up by its name.
-keep class com.googlecode.tesseract.android.** { *; }
-keep class com.googlecode.leptonica.android.** { *; }
