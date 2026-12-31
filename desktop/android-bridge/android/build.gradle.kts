plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
}
android {
    namespace = "com.litchi.bridge"
    compileSdk = 35
    defaultConfig {
        minSdk = 24
        consumerProguardFiles("consumer-rules.pro")
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    buildFeatures { buildConfig = true }
}
dependencies {
    implementation(project(":tauri-android"))
    compileOnly(files("libs/libbox.aar"))
}
tasks.named("preBuild") {
    doFirst {
        check(file("libs/libbox.aar").isFile) {
            "Missing pinned libbox AAR. Run tool/build_libbox_android.sh and copy android/app/libs/libbox.aar into desktop/android-bridge/android/libs."
        }
    }
}
