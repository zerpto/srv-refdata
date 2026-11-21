# Zerpto reference data

| Folder | What |
| --- | --- |
| [`service/`](service) | The Rust service (Loco), service name `master-data`: shared reference data, regions and currencies (read-only). HTTP `4002`, gRPC `5002`. See its [README](service/README.md) |
| [`federation/`](federation) | Its federated frontend (port `3002`): a placeholder page that `web.app` cannot load yet. See its [README](federation/README.md) |

One git repository covers both. The CI workflows in `.github/` run inside `service/`.

## Docker

One image holds the backend and the frontend. Build it from the root of this repository:

```sh
docker build -t zerpto/reference-data .
```

`srv-core`, `contract-proto` and `web-ui` are downloaded from GitHub at the commits pinned at the top of the
[Dockerfile](Dockerfile). Override one with `--build-arg`, for example
`--build-arg CORE_REF=https://github.com/zerpto/srv-core.git#main`. For private repositories, pass
`--secret id=GIT_AUTH_TOKEN`. The build uses `cargo build --locked`, so commit `service/Cargo.lock` up to date.

Postgres, Redis and NATS run outside the container:

```sh
docker run --env-file <env-file> \
  -p 4002:4002 -p 5002:5002 -p 3002:3002 -v reference-data-data:/data zerpto/reference-data
```

| Port | What | Setting |
| --- | --- | --- |
| `4002` | Backend HTTP | `PORT` |
| `5002` | Backend gRPC | `GRPC_PORT` |
| `3002` | Frontend | `FRONTEND_PORT` |

The env file must set these; [service/config/production.yaml](service/config/production.yaml) has no default for them:

| Variables | Used for |
| --- | --- |
| `DATABASE_URL` | This service's own Postgres database |
| `REDIS_URL` | Queue and cache; give the service its own database number |
| `NATS_URL` | Events (required even with `EVENTS_ENABLED=false`) |
| `JWT_SECRET` | Token check; identical in every service |
| `HOST`, `WEB_APP_URL` | Public address of the API and the CORS origin of the web app |

Also set `EXTENSION_URL` to the frontend's public address (default `http://localhost:<frontend port>`). IAM fetches
the extension's manifest from its `REFERENCE_DATA_MANIFEST_URL`, which is the address where IAM reaches this frontend
plus `/manifest.yaml`.

Migrations, including the region seed, run on boot (`DB_AUTO_MIGRATE`, default `true`). Any command other than `serve`
runs as given, for example `refdata db migrate` or `refdata scheduler`.
