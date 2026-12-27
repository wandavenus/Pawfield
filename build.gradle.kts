plugins {
    id("com.android.application") version "9.5.3" apply false
    // AGP 9.5.3's built-in Kotlin defaults to KGP 2.2.10, which calls
    // the deprecated Configuration.setVisible (removed in Gradle 11).
    // Pinning KGP 2.5.0 on the classpath (the version AGP 9.6 defaults
    // to) removes that deprecation warning; AGP still applies it.
    id("org.jetbrains.kotlin.android") version "2.5.0" apply false
}
