# proto/

This service has no `.proto` files of its own. The gRPC contracts live in the
proto repo (`com.zerpto.proto`, crate `zerpto-proto`), and this service uses
`zerpto.referencedata.v1` from it (`Cargo.toml`, feature `reference-data`). To
change the contract, edit that repo (additive only; see its `AGENTS.md`), then
bump the dependency here. Needs `protoc` (`brew install protobuf`).
