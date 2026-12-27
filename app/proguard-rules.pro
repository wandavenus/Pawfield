# JNI bridge: nama method external dicari native by-name
# (Java_dev_wndavenz_pawfield_Pitterpat_*), jangan rename/strip.
-keep class dev.wndavenz.pawfield.Pitterpat {
    native <methods>;
}
-keepclasseswithmembernames class * {
    native <methods>;
}
