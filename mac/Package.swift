// swift-tools-version: 5.9
import PackageDescription

let package = Package(
  name: "Calepin",
  platforms: [.macOS(.v14)],
  targets: [
    .systemLibrary(name: "CalepinCoreFFI"),
    .target(name: "CalepinCore", dependencies: ["CalepinCoreFFI"]),
    .executableTarget(
      name: "Calepin",
      dependencies: ["CalepinCore"],
      swiftSettings: [.unsafeFlags(["-warnings-as-errors"])],
      linkerSettings: [.unsafeFlags(["../target/release/libcalepin_core.a"])]
    ),
  ]
)
