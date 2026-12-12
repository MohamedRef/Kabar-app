pluginManagement {
    repositories {
        // Google's mirror of Maven Central first: Maven Central answers 429
        // (Too Many Requests) to busy GitHub runners (2026-12-12).
        maven("https://maven-central.storage-download.googleapis.com/maven2/")
        gradlePluginPortal()
        mavenCentral()
    }
}
rootProject.name = "kabar-webview-guard-tests"
