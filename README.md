![Rust](https://img.shields.io/badge/Rust-000000?style=flat&logo=rust&logoColor=white)

# Typst Render Server

Renders Typst markup to PNG over HTTP.

```sh
cargo r -r -- 8067 # defaults to 8080 if not provided.
```

### Route

`POST /render-highres` accepts Typst source as the request body and returns `image/png`.
