plugins {
    kotlin("jvm") version "2.1.20"
    `maven-publish`
}

group = "cloud.superapi"
version = System.getenv("SDK_VERSION")?.removePrefix("v") ?: "0.1.0"

repositories {
    mavenCentral()
}

dependencies {
    implementation("net.java.dev.jna:jna:5.16.0")
    testImplementation(kotlin("test"))
}

kotlin {
    jvmToolchain(21)
}

publishing {
    publications {
        create<MavenPublication>("gpr") {
            from(components["java"])
            artifactId = "super-api-sdk"
            pom {
                name.set("super-api-sdk")
                description.set("Kotlin/JVM SDK for super-api backed by the shared Rust core via UniFFI")
                url.set("https://github.com/super-api-cloud/super-api")
                licenses {
                    license {
                        name.set("MIT License")
                        url.set("https://opensource.org/licenses/MIT")
                    }
                }
            }
        }
    }
    repositories {
        maven {
            name = "GitHubPackages"
            url = uri("https://maven.pkg.github.com/super-api-cloud/super-api")
            credentials {
                username = System.getenv("GITHUB_ACTOR") ?: ""
                password = System.getenv("GITHUB_TOKEN") ?: ""
            }
        }
    }
}
