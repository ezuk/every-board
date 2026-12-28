// swift-tools-version: 6.0
// The engine for Swift. Its binary part is built first: tools/build.sh ios-sim (or ios).
import PackageDescription

let package = Package(
    name: "LudiiEngine",
    platforms: [.iOS(.v18), .macOS(.v15)],
    products: [.library(name: "LudiiEngine", targets: ["LudiiEngine"])],
    targets: [
        .binaryTarget(name: "Ludii", path: "ios/Engine/Ludii.xcframework"),
        .target(name: "LudiiEngine", dependencies: ["Ludii"], path: "ios/LudiiEngine"),
    ]
)
