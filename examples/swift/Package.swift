// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "Ferry",
    platforms: [.macOS(.v15)],
    dependencies: [.package(name: "LudiiEngine", path: "../..")],
    targets: [
        .executableTarget(
            name: "ferry", dependencies: [.product(name: "LudiiEngine", package: "LudiiEngine")],
            path: ".", sources: ["main.swift"])
    ]
)
