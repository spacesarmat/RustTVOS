# Repository Layout

```text
rust-tv-os/
├── AGENTS.md
├── README.md
├── Cargo.toml
├── rust-toolchain.toml
├── .gitignore
├── crates/
│   ├── contracts/
│   │   ├── platform-contract/
│   │   ├── device-contract/
│   │   ├── display-contract/
│   │   ├── audio-contract/
│   │   ├── input-contract/
│   │   ├── storage-contract/
│   │   ├── network-contract/
│   │   ├── media-contract/
│   │   └── app-contract/
│   ├── core/
│   │   ├── capability-model/
│   │   ├── service-supervisor/
│   │   ├── app-lifecycle/
│   │   └── diagnostics-core/
│   ├── services/
│   │   ├── device-service/
│   │   ├── media-service/
│   │   ├── app-service/
│   │   ├── update-service/
│   │   └── settings-service/
│   ├── platform-redox/
│   ├── platform-tizen-linux/
│   ├── runtime/
│   │   ├── native-runtime/
│   │   └── web-runtime-adapter/
│   ├── ui/
│   └── tools/
├── platforms/
│   ├── redox/
│   └── tizen-linux/
├── tests/
│   ├── conformance/
│   ├── integration/
│   ├── hardware/
│   └── compatibility-fixtures/
├── docs/
│   ├── knowledge/
│   ├── architecture/
│   ├── adr/
│   ├── specifications/
│   ├── roadmap/
│   ├── compatibility/
│   ├── security/
│   └── operations/
└── scripts/
```

The initial workspace should contain only compilable contract/core crates and a host test harness. Do not create placeholder binaries that pretend to implement OS functionality.
