import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
}
android {
    namespace = "com.litchi.bridge"
    compileSdk = 36
    defaultConfig {
        minSdk = 24
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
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
    androidTestImplementation("androidx.test.ext:junit:1.1.5")
    androidTestImplementation("androidx.test:runner:1.5.2")
    androidTestImplementation("androidx.test:core:1.5.0")
    androidTestImplementation(files("libs/libbox.aar"))
    implementation(project(":tauri-android"))
    compileOnly(files("libs/libbox.aar"))
}
val pinnedLibbox = layout.projectDirectory.file("libs/libbox.aar").asFile
tasks.named("preBuild") {
    inputs.file(pinnedLibbox)
    doFirst {
        check(pinnedLibbox.isFile) {
            "Missing pinned libbox AAR. Run tool/build_libbox_android.sh and copy android/app/libs/libbox.aar into desktop/android-bridge/android/libs."
        }
    }
}
