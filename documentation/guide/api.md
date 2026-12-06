# Website API

The website of Blossom has a small public API, made for assistants and scripts that answer questions about Blossom. It only reads: it searches this documentation and says which version of Blossom is the latest. It needs no account and no key, and it is not the way an agent talks to the app; that is the [adapter protocol](architecture/protocol.md).

The API is described in OpenAPI 3.1 at [`/openapi.json`](https://www.blossm.sh/openapi.json), and listed at `/.well-known/api-catalog`.

## Search the documentation

```sh
curl "https://www.blossm.sh/api/v1/search?query=permission+requests&limit=3"
```

`query` is what to look for, up to 200 characters. `limit` is how many results come back, from 1 to 50, and 10 when it is left out. Each result has its `type` (`page`, `heading` or `text`), the `url` of the page or of the heading, and the `content` that matched.

```json
{
  "query": "permission requests",
  "results": [
    {
      "type": "page",
      "url": "https://www.blossm.sh/docs/permissions",
      "content": "Permissions"
    }
  ]
}
```

## The latest release

```sh
curl "https://www.blossm.sh/api/v1/release"
```

It answers with the `version`, the day it was `published`, the page of its `notes`, the command of `homebrew` that installs it and, when the release attaches one, the `archive` to download. While Blossom has no release yet, it answers `404` with the code `release_not_found`.

## Every page as Markdown

Every page of the website is also served as Markdown, which costs an assistant far fewer tokens than its HTML. Ask for it with the header `Accept: text/markdown`, or add `.md` to the address of a page of the documentation:

```sh
curl -H "Accept: text/markdown" "https://www.blossm.sh/docs/installation"
curl "https://www.blossm.sh/docs/installation.md"
```

[`/llms.txt`](https://www.blossm.sh/llms.txt) lists every page, and `/llms-full.txt` holds the whole documentation in one file.

## Errors

An error is JSON, as [RFC 9457](https://www.rfc-editor.org/rfc/rfc9457) describes it, with the type `application/problem+json`. Besides `title`, `status` and `detail`, it carries a `code` that never changes and a `resolution` that says what to do next.

| Status | Code | When |
|---|---|---|
| 400 | `invalid_query` | `query` is missing, empty or longer than 200 characters |
| 400 | `invalid_limit` | `limit` is not a whole number from 1 to 50 |
| 404 | `release_not_found` | Blossom has no release yet |
| 404 | `route_not_found` | The address is not part of the API |
| 405 | `method_not_allowed` | The method is not `GET` |

## Versions

The addresses of the API start with `/api/v1`. A change that would break a program that uses it, such as removing a field or changing what one means, gets a new address, `/api/v2`, and leaves `/api/v1` as it was. New fields can appear in `v1` at any time, so ignore the ones you do not know.

A version that is going to be removed says so first: for at least six months before it stops answering, every answer of that version carries the headers `Deprecation`, with the day it was announced, and `Sunset`, with the day it stops, and this page says which version replaces it.

## Limits

The API asks for no key and counts no requests, so it sends no rate limit headers. Its answers are cached for five minutes, so asking again soon costs nothing; please do not ask more than once a second. It only reads, so a request can be sent again safely, and no answer is paged: `limit` is the most a search returns.
