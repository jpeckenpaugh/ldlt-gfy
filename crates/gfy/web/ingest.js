/*
 * Graphify browser-side repository ingestion helpers.
 *
 * Zero-dependency vanilla JS module exposing `GraphifyIngest` on `globalThis`
 * (compatible with <script>, Worker importScripts(), and Node module.exports).
 * Walks a File System Access API `FileSystemDirectoryHandle` and packs files
 * into the compact length-prefixed binary bundle decoded by
 * `graphify_wasm::ingest::decode_file_bundle`.
 */
(function (root) {
  "use strict";

  var DEFAULT_MAX_FILE_BYTES = 1024 * 1024; // 1 MiB
  var DEFAULT_MAX_FILES = 50000;
  var BINARY_SNIFF_BYTES = 8192;

  var DEFAULT_SKIP_DIRS = new Set([
    ".git",
    "target",
    ".venv",
    "node_modules",
    "__pycache__",
    "dist",
    "build",
  ]);

  var BINARY_EXTENSIONS = new Set([
    "png",
    "jpg",
    "jpeg",
    "gif",
    "webp",
    "ico",
    "bmp",
    "tiff",
    "tif",
    "avif",
    "pdf",
    "zip",
    "gz",
    "tgz",
    "tar",
    "bz2",
    "xz",
    "7z",
    "rar",
    "wasm",
    "o",
    "obj",
    "a",
    "lib",
    "so",
    "dylib",
    "dll",
    "exe",
    "class",
    "pyc",
    "pyo",
    "jar",
    "war",
    "ttf",
    "otf",
    "woff",
    "woff2",
    "eot",
    "mp3",
    "mp4",
    "mov",
    "avi",
    "mkv",
    "wav",
    "flac",
    "ogg",
    "webm",
    "bin",
    "dat",
    "db",
    "sqlite",
    "sqlite3",
    "lockb",
    "DS_Store",
  ]);

  function extensionOf(name) {
    var dot = name.lastIndexOf(".");
    if (dot <= 0 || dot === name.length - 1) return "";
    return name.slice(dot + 1).toLowerCase();
  }

  function isLikelyBinaryName(name) {
    if (name === ".DS_Store") return true;
    var ext = extensionOf(name);
    return ext !== "" && BINARY_EXTENSIONS.has(ext);
  }

  function hasNullByte(bytes) {
    var limit = Math.min(bytes.length, BINARY_SNIFF_BYTES);
    for (var i = 0; i < limit; i++) {
      if (bytes[i] === 0) return true;
    }
    return false;
  }

  function buildSkipDirSet(skipDirs) {
    if (!skipDirs) return DEFAULT_SKIP_DIRS;
    if (skipDirs instanceof Set) return skipDirs;
    if (Array.isArray(skipDirs)) return new Set(skipDirs);
    return DEFAULT_SKIP_DIRS;
  }

  /**
   * Recursively walk a File System Access API `FileSystemDirectoryHandle`.
   *
   * Skips `.git`, `target`, `.venv`, `node_modules`, `__pycache__`, `dist`,
   * `build`, binary files, and files larger than `maxFileBytes` (default 1 MiB).
   *
   * @param {FileSystemDirectoryHandle} dirHandle
   * @param {Object} [options]
   * @param {number} [options.maxFileBytes=1048576]
   * @param {number} [options.maxFiles=50000]
   * @param {Set<string>|string[]} [options.skipDirs]
   * @param {function} [options.onProgress]
   * @param {AbortSignal} [options.signal]
   * @returns {Promise<Array<{path: string, text: string}>>}
   */
  async function walkDirectoryHandle(dirHandle, options) {
    if (!dirHandle || typeof dirHandle.entries !== "function") {
      throw new TypeError("walkDirectoryHandle requires a FileSystemDirectoryHandle");
    }
    options = options || {};
    var maxFileBytes =
      typeof options.maxFileBytes === "number" && options.maxFileBytes > 0
        ? options.maxFileBytes
        : DEFAULT_MAX_FILE_BYTES;
    var maxFiles =
      typeof options.maxFiles === "number" && options.maxFiles > 0
        ? options.maxFiles
        : DEFAULT_MAX_FILES;
    var skipDirs = buildSkipDirSet(options.skipDirs);
    var onProgress = typeof options.onProgress === "function" ? options.onProgress : null;
    var signal = options.signal || null;

    var decoder = new TextDecoder("utf-8", { fatal: false });
    var results = [];
    var totalBytes = 0;

    async function walk(handle, prefix) {
      if (signal && signal.aborted) {
        throw new Error("Directory walk aborted");
      }
      for await (var entry of handle.entries()) {
        if (signal && signal.aborted) {
          throw new Error("Directory walk aborted");
        }
        if (results.length >= maxFiles) {
          return;
        }
        var name = entry[0];
        var child = entry[1];
        if (!name || !child) continue;

        if (child.kind === "directory") {
          if (skipDirs.has(name)) continue;
          var nextPrefix = prefix ? prefix + "/" + name : name;
          await walk(child, nextPrefix);
          continue;
        }

        if (child.kind !== "file") continue;
        if (isLikelyBinaryName(name)) continue;

        var file;
        try {
          file = await child.getFile();
        } catch (_err) {
          continue;
        }
        if (!file || typeof file.size !== "number" || file.size > maxFileBytes) {
          continue;
        }

        var buffer;
        try {
          buffer = await file.arrayBuffer();
        } catch (_err) {
          continue;
        }
        var bytes = new Uint8Array(buffer);
        if (hasNullByte(bytes)) continue;

        var relPath = prefix ? prefix + "/" + name : name;
        var text = decoder.decode(bytes);
        results.push({ path: relPath, text: text });
        totalBytes += bytes.length;

        if (onProgress) {
          onProgress({
            filesFound: results.length,
            bytesRead: totalBytes,
            currentPath: relPath,
          });
        }
      }
    }

    await walk(dirHandle, "");
    results.sort(function (a, b) {
      return a.path < b.path ? -1 : a.path > b.path ? 1 : 0;
    });
    return results;
  }

  /**
   * Pack `[{ path, text }]` into the length-prefixed binary bundle format
   * expected by `graphify_wasm::ingest::decode_file_bundle`:
   *
   *   u32 file_count (LE)
   *   repeat file_count times:
   *     u32 path_len (LE) + path_utf8
   *     u32 content_len (LE) + content_utf8
   *
   * @param {Array<{path: string, text: string}>} files
   * @returns {Uint8Array}
   */
  function packFileBundle(files) {
    if (!Array.isArray(files)) {
      throw new TypeError("packFileBundle expects an array of { path, text } objects");
    }
    var encoder = new TextEncoder();
    var encoded = new Array(files.length);
    var totalLen = 4;

    for (var i = 0; i < files.length; i++) {
      var item = files[i];
      if (!item || typeof item.path !== "string" || typeof item.text !== "string") {
        throw new TypeError("packFileBundle entry " + i + " must have string path and text");
      }
      var pathBytes = encoder.encode(item.path);
      var textBytes = encoder.encode(item.text);
      encoded[i] = { pathBytes: pathBytes, textBytes: textBytes };
      totalLen += 4 + pathBytes.length + 4 + textBytes.length;
    }

    var out = new Uint8Array(totalLen);
    var view = new DataView(out.buffer);
    var offset = 0;

    view.setUint32(offset, files.length >>> 0, true);
    offset += 4;

    for (var j = 0; j < encoded.length; j++) {
      var pair = encoded[j];
      view.setUint32(offset, pair.pathBytes.length >>> 0, true);
      offset += 4;
      out.set(pair.pathBytes, offset);
      offset += pair.pathBytes.length;

      view.setUint32(offset, pair.textBytes.length >>> 0, true);
      offset += 4;
      out.set(pair.textBytes, offset);
      offset += pair.textBytes.length;
    }

    return out;
  }

  /**
   * Decode a binary bundle created by `packFileBundle` back into `[{ path, text }]`.
   *
   * @param {Uint8Array|ArrayBuffer} input
   * @returns {Array<{path: string, text: string}>}
   */
  function unpackFileBundle(input) {
    var bytes =
      input instanceof Uint8Array
        ? input
        : input instanceof ArrayBuffer
          ? new Uint8Array(input)
          : ArrayBuffer.isView(input)
            ? new Uint8Array(input.buffer, input.byteOffset, input.byteLength)
            : null;
    if (!bytes) {
      throw new TypeError("unpackFileBundle expects Uint8Array or ArrayBuffer");
    }
    if (bytes.byteLength < 4) {
      throw new RangeError("Bundle too short to contain file_count");
    }
    var view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    var decoder = new TextDecoder("utf-8", { fatal: true });
    var offset = 0;
    var count = view.getUint32(offset, true);
    offset += 4;

    var files = new Array(count);
    for (var i = 0; i < count; i++) {
      if (offset + 4 > bytes.byteLength) {
        throw new RangeError("Unexpected EOF reading path_len at entry " + i);
      }
      var pathLen = view.getUint32(offset, true);
      offset += 4;
      if (offset + pathLen > bytes.byteLength) {
        throw new RangeError("Unexpected EOF reading path bytes at entry " + i);
      }
      var path = decoder.decode(bytes.subarray(offset, offset + pathLen));
      offset += pathLen;

      if (offset + 4 > bytes.byteLength) {
        throw new RangeError("Unexpected EOF reading content_len at entry " + i);
      }
      var contentLen = view.getUint32(offset, true);
      offset += 4;
      if (offset + contentLen > bytes.byteLength) {
        throw new RangeError("Unexpected EOF reading content bytes at entry " + i);
      }
      var text = decoder.decode(bytes.subarray(offset, offset + contentLen));
      offset += contentLen;

      files[i] = { path: path, text: text };
    }
    if (offset !== bytes.byteLength) {
      throw new RangeError("Trailing bytes after bundle entries");
    }
    return files;
  }

  var GraphifyIngest = {
    DEFAULT_MAX_FILE_BYTES: DEFAULT_MAX_FILE_BYTES,
    DEFAULT_MAX_FILES: DEFAULT_MAX_FILES,
    DEFAULT_SKIP_DIRS: DEFAULT_SKIP_DIRS,
    walkDirectoryHandle: walkDirectoryHandle,
    packFileBundle: packFileBundle,
    unpackFileBundle: unpackFileBundle,
  };

  root.GraphifyIngest = GraphifyIngest;
  if (typeof module !== "undefined" && module.exports) {
    module.exports = GraphifyIngest;
  }
})(typeof globalThis !== "undefined" ? globalThis : self);
