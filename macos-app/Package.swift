// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "rustScreenRecorderApp",
    platforms: [.macOS(.v14)],
    targets: [
        .executableTarget(
            name: "rustScreenRecorderApp",
            path: "Sources/rustScreenRecorderApp",
            resources: [.copy("Resources/logo.png")]
        ),
        .testTarget(
            name: "rustScreenRecorderAppTests",
            dependencies: ["rustScreenRecorderApp"],
            path: "Tests/rustScreenRecorderAppTests"
        )
    ]
)
