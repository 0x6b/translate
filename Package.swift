// swift-tools-version: 6.2
import PackageDescription

let package = Package(
  name: "translate",
  platforms: [
    .macOS(.v26)
  ],
  products: [
    .executable(name: "translate", targets: ["translate"])
  ],
  dependencies: [
    .package(url: "https://github.com/apple/swift-argument-parser", from: "1.6.1")
  ],
  targets: [
    .executableTarget(
      name: "translate",
      dependencies: [
        .product(name: "ArgumentParser", package: "swift-argument-parser")
      ],
      path: "Sources"
    )
  ]
)
