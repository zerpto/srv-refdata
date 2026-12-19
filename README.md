# Zerpto reference data

| Folder | What |
| --- | --- |
| [`service/`](service) | The Rust service (Loco), service name `master-data`: shared reference data, regions and currencies (read-only). HTTP `4002`, gRPC `5002`. See its [README](service/README.md) |
| [`federation/`](federation) | Its federated frontend (port `3002`): a placeholder page that `web.app` cannot load yet. See its [README](federation/README.md) |

One git repository covers both. The CI workflows in `.github/` run inside `service/`.

## Docker

One image holds the backend and the frontend. Build it with the [Makefile](Makefile) from the root of this repository
(`make help` lists the targets; needs Docker with BuildKit):

```sh
make build-dev     # fast build (no LTO), tag zerpto/refdata:dev, local contract.proto and web.ui as build contexts
make build-prod    # release build (fat LTO), tag zerpto/refdata:<version> (scripts/version.py), everything from GitHub
```

The two targets differ only in where the shared code comes from, which the manifests decide:

| | `service/Cargo.toml` | `federation/package.json` |
| --- | --- | --- |
| `build-dev` | `zerpto-proto = { path = "../../contract.proto/crate", ... }` | `"@zerpto/ui": "link:../../web.ui"` |
| `build-prod` | `zerpto-proto = { git = ".../contract-proto", tag = "vX.Y.Z", ... }` | `"@zerpto/ui": "git+https://github.com/zerpto/web-ui.git#semver:~0.1.0"` |

`build-dev` passes the folders `../contract.proto` and `../web.ui` as BuildKit named contexts (`CONTRACT_PROTO_DIR`,
`WEB_UI_DIR`); with git manifests they are unused. `build-prod` passes none and stops with a message if a manifest still
points to a local folder. To switch, edit the two manifests and refresh the lockfiles (`cargo update --workspace` in
`service/`, `pnpm install` in `federation/`): the image builds with `--locked` and `--frozen-lockfile`. `zerpto-core`
always comes from git.

The GitHub token (build secret `GIT_AUTH_TOKEN`, never stored in the image) comes from the environment variable
`GIT_AUTH_TOKEN` or the file named by `GIT_AUTH_TOKEN_FILE`. `DOCKER_BUILD_ARGS` adds flags, for example
`DOCKER_BUILD_ARGS="--no-cache --progress=plain"`.

It starts from two shared base images (see `infra.container` in the monorepo):
`ghcr.io/zerpto/baseimg-builder:0.1.1` for the build stages and `ghcr.io/zerpto/baseimg-runtime:0.1.1` for the final
image. If the packages are private, run `docker login ghcr.io` first. Downloads and compiled Rust dependencies are kept in
BuildKit caches shared with the other services on the same builder.

| Build argument | Default | |
| --- | --- | --- |
| `PRODUCTION` | `true` | `true`: fully optimised binary (fat LTO, size). `make build-dev` sets it to `false` |
| `BUILDER_IMAGE`, `RUNTIME_IMAGE` | the `ghcr.io/zerpto/baseimg-*` images above | The base images, for example local `:dev` builds of `infra.container` |
| `BUILD_SHA` | | Commit id, compiled into the app's version and the Sentry release |
| `HTTP_PORT`, `GRPC_PORT`, `FRONTEND_PORT` | `80`, `50051`, `3030` | The image's default ports |

The ports can also be changed without a rebuild, when the container starts: set `PORT`, `GRPC_PORT` or `FRONTEND_PORT`.
The [Dockerfile](Dockerfile) and [docker/](docker) are the same in every service except the values under "The service"
at the top of the Dockerfile (`SERVICE` and the three ports).

The build uses `cargo build --locked`, so commit `service/Cargo.lock` up to date.

Postgres, Redis and NATS run outside the container:

```sh
docker run --env-file <env-file> \
  -p 80:80 -p 50051:50051 -p 3030:3030 -v refdata-data:/data zerpto/refdata:<version>
```

| Port | What | Setting |
| --- | --- | --- |
| `80` | Backend HTTP | `PORT` |
| `50051` | Backend gRPC | `GRPC_PORT` |
| `3030` | Frontend | `FRONTEND_PORT` |

The env file must set these; [service/config/production.yaml](service/config/production.yaml) has no default for them:

| Variables | Used for |
| --- | --- |
| `DATABASE_URL` | This service's own Postgres database |
| `REDIS_URL` | Queue and cache; give the service its own database number |
| `NATS_URL` | Events (required even with `EVENTS_ENABLED=false`) |
| `JWT_SECRET` | Token check; identical in every service |
| `HOST`, `WEB_APP_URL` | Public address of the API and the CORS origin of the web app |

Also set `EXTENSION_URL` to the frontend's public address (default `http://localhost:<frontend port>`). IAM fetches
the extension's manifest from its `REFERENCE_DATA_MANIFEST_URL`, which is the address where IAM reaches this backend
plus `/manifest.yaml`. The backend serves the root `manifest.yaml`, filling its `remote` from `EXTENSION_URL`.

Migrations, including the region seed, run on boot (`DB_AUTO_MIGRATE`, default `true`). Any command other than `serve`
runs as given, for example `refdata db migrate` or `refdata scheduler`.

Merging the Set Version pull request (below) and publishing the draft release it leaves, or publishing a GitHub release by hand with a version tag (`v1.2.3`), builds the optimised image (`PRODUCTION=true`) for `linux/amd64` and `linux/arm64`
and pushes it as `ghcr.io/<owner>/refdata`, tagged `1.2.3`, `1.2` and `latest`
([release-build.yaml](.github/workflows/release-build.yaml)). It needs the repository secret `REPO_READ_TOKEN` (a token
that can read `srv-core`, `contract-proto`, `web-ui` and `web-sdk`), read access to the packages `baseimg-builder` and
`baseimg-runtime` (published by `infra.container`), and optionally the repository variable `BASE_IMAGE_TAG` to pin the
base images (default `0.1.1`). The image layers are cached in the registry (`ghcr.io/<owner>/refdata-buildcache` (one tag per architecture)), so no run
has to warm a cache first.

### Setting the version

The repository has one version, in `federation/package.json`, `service/Cargo.toml`, `service/migration/Cargo.toml` and
`service/Cargo.lock` and `manifest.yaml`. `python3 scripts/version.py set 0.2.0` writes all of them and
`python3 scripts/version.py check` fails if they differ.

On GitHub, run the workflow [Set Version](.github/workflows/version.yaml) with the new version: it opens a pull
request on `main` from `release/v<version>`. Merging it makes [Tag Version](.github/workflows/tag.yaml) push the tag
`v<version>`. It also creates a draft GitHub release (generated notes; a version such as `0.2.0-rc.1` is marked as a pre-release). Publishing the draft starts [release-build.yaml](.github/workflows/release-build.yaml), which builds and publishes the image. The repository
setting "Allow GitHub Actions to create and approve pull requests" must be on, and CI does not start on that pull
request by itself (close and reopen it).
