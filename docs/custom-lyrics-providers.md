# Custom lyric providers

Spotifast can import custom lyric-provider manifests from **Settings → My settings → Custom lyric providers**.

A provider manifest is a JSON configuration file, not an executable script. Spotifast will only send requests to HTTPS endpoints. The provider is queried after local-file and Spotify lyrics, and before the built-in LRCLIB fallback.

## Manifest format

Save a file such as `my-provider.json`:

```json
{
  "name": "Example lyrics service",
  "endpoint": "https://lyrics.example.net/api/lyrics",
  "parameters": {
    "artist": "artist",
    "title": "title",
    "album": "album",
    "duration": "duration"
  }
}
```

Only `name` and `endpoint` are required. The `parameters` object is optional; omitted names use the defaults shown above. Empty parameter names omit that value from the request. The duration value is sent in whole seconds. Spotifast sends a GET request with the selected query parameters.

The name must be 1–100 characters. Parameter names may contain letters, numbers, underscores and hyphens. The endpoint must be an HTTPS URL without embedded credentials or a fragment.

## Response formats

A provider may return raw LRC or plain lyric text:

```text
[00:00.00]First line
[00:04.20]Second line
```

It may also return JSON with one of these string fields: `syncedLyrics`, `synced_lyrics`, `lyrics`, `plainLyrics`, `plain_lyrics` or `text`. LRC timestamps are parsed automatically. A JSON response may instead set `"instrumental": true`.

Example:

```json
{
  "syncedLyrics": "[00:00.00]First line\n[00:04.20]Second line"
}
```

Responses are limited to 1 MiB and each provider request has a five-second timeout. Provider failures or empty results do not block the next provider or LRCLIB. Imported manifests are stored in Spotifast's config folder under `lyrics-plugins`; remove a provider from the same Settings page.
