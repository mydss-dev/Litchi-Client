import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
}
android {
    namespace = "com.litchi.bridge"
    compileSdk = 37
    defaultConfig {
        minSdk = 24
        consumerProguardFiles("consumer-rules.pro")
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    buildFeatures { buildConfig = true }
}
kotlin { compilerOptions { jvmTarget = JvmTarget.JVM_17 } }
dependencies {
    implementation("androidx.activity:activity-ktx:1.10.1")
    testImplementation("junit:junit:4.13.2")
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
