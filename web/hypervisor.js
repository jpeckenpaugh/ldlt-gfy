/*
 * Graphify WASM hypervisor.
 *
 * Zero-dependency bridge between the browser host and `graphify_wasm.wasm`.
 * Exposes a classic global (`GraphifyHypervisor`) so it can be loaded by a
 * plain <script> tag on the main thread or with importScripts() in a worker,
 * and is also exported via module.exports for Node-based smoke tests.
 */
(function (root) {
  "use strict";

  var OPFS_FILE = "graph.bin";

  function defaultWasmUrl() {
    try {
      if (typeof document !== "undefined" && document.currentScript && document.currentScript.src) {
        return new URL("./graphify_wasm.wasm", document.currentScript.src).href;
      }
    } catch (_err) {
      /* fall through */
    }
    return "./graphify_wasm.wasm";
  }

  function toUint8Array(value) {
    if (value instanceof Uint8Array) return value;
    if (value instanceof ArrayBuffer) return new Uint8Array(value);
    if (ArrayBuffer.isView(value)) {
      return new Uint8Array(value.buffer, value.byteOffset, value.byteLength);
    }
    throw new TypeError("Expected bytes as Uint8Array or ArrayBuffer");
  }

  var SNAPSHOT_MAGIC = [71, 80, 72, 89, 66, 73, 78, 49]; // "GPHYBIN1"
  var HEADER_LEN = 44;
  var NODE_RECORD_LEN = 36;
  var EDGE_RECORD_LEN = 16;

  function parseSnapshotLayout(input) {
    if (input.length < HEADER_LEN) {
      throw new Error("Invalid snapshot: truncated header");
    }
    for (var i = 0; i < SNAPSHOT_MAGIC.length; i++) {
      if (input[i] !== SNAPSHOT_MAGIC[i]) {
        throw new Error("Invalid snapshot magic");
      }
    }
    var view = new DataView(input.buffer, input.byteOffset, input.byteLength);
    var version = view.getUint32(8, true);
    if (version !== 1) {
      throw new Error("Unsupported snapshot version " + version);
    }
    var flags = view.getUint32(12, true);
    var reserved = view.getUint32(40, true);
    if (flags !== 0 || reserved !== 0) {
      throw new Error("Invalid snapshot header");
    }
    var stringCount = view.getUint32(24, true);
    var nodeCount = view.getUint32(28, true);
    var edgeCount = view.getUint32(32, true);
    var labelCount = view.getUint32(36, true);

    var cursor = HEADER_LEN;
    var stringStarts = new Uint32Array(stringCount);
    var stringLengths = new Uint32Array(stringCount);
    for (var s = 0; s < stringCount; s++) {
      if (cursor + 4 > input.length) {
        throw new Error("Invalid snapshot: truncated string table");
      }
      var len = view.getUint32(cursor, true);
      cursor += 4;
      if (cursor + len > input.length) {
        throw new Error("Invalid snapshot: truncated string table");
      }
      stringStarts[s] = cursor;
      stringLengths[s] = len;
      cursor += len;
    }
    for (var l = 0; l < labelCount; l++) {
      if (cursor + 8 > input.length) {
        throw new Error("Invalid snapshot: truncated label table");
      }
      var labelLen = view.getUint32(cursor + 4, true);
      cursor += 8;
      if (cursor + labelLen > input.length) {
        throw new Error("Invalid snapshot: truncated label table");
      }
      cursor += labelLen;
    }
    cursor += (4 - (cursor % 4)) % 4;
    var nodesStart = cursor;
    var nodesEnd = nodesStart + nodeCount * NODE_RECORD_LEN;
    if (nodesEnd > input.length) {
      throw new Error("Invalid snapshot: truncated node table");
    }
    var edgesStart = nodesEnd;
    var edgesEnd = edgesStart + edgeCount * EDGE_RECORD_LEN;
    if (edgesEnd > input.length) {
      throw new Error("Invalid snapshot: truncated edge table");
    }
    if (edgesEnd !== input.length) {
      throw new Error("Invalid snapshot: trailing bytes");
    }
    return {
      input: input,
      view: view,
      stringCount: stringCount,
      stringStarts: stringStarts,
      stringLengths: stringLengths,
      nodeCount: nodeCount,
      edgeCount: edgeCount,
      labelCount: labelCount,
      nodesStart: nodesStart,
      edgesStart: edgesStart
    };
  }

  function makeStringReader(layout) {
    var decoder = new TextDecoder();
    var cache = new Map();
    return function (sid) {
      if (sid >= layout.stringCount) {
        throw new Error("Invalid string reference");
      }
      if (cache.has(sid)) return cache.get(sid);
      var start = layout.stringStarts[sid];
      var len = layout.stringLengths[sid];
      var text = decoder.decode(layout.input.subarray(start, start + len));
      cache.set(sid, text);
      return text;
    };
  }

  /** Whether bytes start with the gzip magic header. */
  GraphifyHypervisor.isGzip = function (bytes) {
    var input = toUint8Array(bytes);
    return input.length >= 2 && input[0] === 0x1f && input[1] === 0x8b;
  };

  /** Decompress gzip bytes using the browser's native DecompressionStream. */
  GraphifyHypervisor.decompressGzip = function (bytes) {
    var input = toUint8Array(bytes);
    var Ctor = (root && root.DecompressionStream) ||
      (typeof DecompressionStream !== "undefined" ? DecompressionStream : null);
    if (typeof Ctor !== "function") {
      return Promise.reject(new Error("DecompressionStream is not available in this browser"));
    }
    var decompressed;
    try {
      decompressed = new Blob([input]).stream().pipeThrough(new Ctor("gzip"));
    } catch (err) {
      return Promise.reject(err);
    }
    return new Response(decompressed).arrayBuffer().then(function (buffer) {
      return new Uint8Array(buffer);
    });
  };

  /**
   * Resolve raw bytes to a graph snapshot, transparently gunzipping
   * `.bin.gz` payloads (detected by extension or gzip magic header).
   */
  GraphifyHypervisor.decodeGraphBytes = function (bytes, nameOrUrl) {
    var input = toUint8Array(bytes);
    var hint = nameOrUrl == null ? "" : String(nameOrUrl);
    var looksGzip = GraphifyHypervisor.isGzip(input) || /\.gz(?:[?#].*)?$/i.test(hint);
    if (!looksGzip) return Promise.resolve(input);
    return GraphifyHypervisor.decompressGzip(input);
  };

  /**
   * List repository namespaces (`<repo>::...` node keys) in a snapshot along
   * with their node counts, sorted by repository name.
   */
  GraphifyHypervisor.listRepos = function (bytes) {
    var layout = parseSnapshotLayout(toUint8Array(bytes));
    var readString = makeStringReader(layout);
    var counts = new Map();
    for (var i = 0; i < layout.nodeCount; i++) {
      var off = layout.nodesStart + i * NODE_RECORD_LEN;
      var key = readString(layout.view.getUint32(off, true));
      var sep = key.indexOf("::");
      if (sep <= 0) continue;
      var repo = key.slice(0, sep);
      counts.set(repo, (counts.get(repo) || 0) + 1);
    }
    var repos = [];
    counts.forEach(function (count, name) {
      repos.push({ name: name, count: count });
    });
    repos.sort(function (a, b) {
      return a.name < b.name ? -1 : a.name > b.name ? 1 : 0;
    });
    return repos;
  };

  /**
   * Return a new snapshot containing only nodes whose key starts with
   * `<repo>::`, with edges remapped to the filtered node table. Returns null
   * when no nodes belong to the repository.
   */
  GraphifyHypervisor.filterGraphByRepo = function (bytes, repo) {
    var input = toUint8Array(bytes);
    var layout = parseSnapshotLayout(input);
    if (!repo) return new Uint8Array(input);
    var readString = makeStringReader(layout);
    var prefix = String(repo) + "::";
    var map = new Int32Array(layout.nodeCount);
    map.fill(-1);
    var selected = 0;
    for (var i = 0; i < layout.nodeCount; i++) {
      var off = layout.nodesStart + i * NODE_RECORD_LEN;
      var key = readString(layout.view.getUint32(off, true));
      if (key.indexOf(prefix) === 0) {
        map[i] = selected++;
      }
    }
    if (selected === 0) return null;

    var retained = 0;
    for (var e = 0; e < layout.edgeCount; e++) {
      var eoff = layout.edgesStart + e * EDGE_RECORD_LEN;
      var src = layout.view.getUint32(eoff, true);
      var dst = layout.view.getUint32(eoff + 4, true);
      if (src < layout.nodeCount && dst < layout.nodeCount && map[src] >= 0 && map[dst] >= 0) {
        retained++;
      }
    }

    var prefixLen = layout.nodesStart;
    var out = new Uint8Array(
      prefixLen + selected * NODE_RECORD_LEN + retained * EDGE_RECORD_LEN
    );
    out.set(input.subarray(0, prefixLen), 0);
    var outView = new DataView(out.buffer);
    outView.setUint32(28, selected, true);
    outView.setUint32(32, retained, true);

    var outNodeOff = prefixLen;
    for (var n = 0; n < layout.nodeCount; n++) {
      if (map[n] < 0) continue;
      var inNodeOff = layout.nodesStart + n * NODE_RECORD_LEN;
      out.set(input.subarray(inNodeOff, inNodeOff + NODE_RECORD_LEN), outNodeOff);
      outNodeOff += NODE_RECORD_LEN;
    }

    var degreeIn = new Uint32Array(selected);
    var degreeOut = new Uint32Array(selected);
    var outEdgeOff = prefixLen + selected * NODE_RECORD_LEN;
    for (var j = 0; j < layout.edgeCount; j++) {
      var inEdgeOff = layout.edgesStart + j * EDGE_RECORD_LEN;
      var oldSrc = layout.view.getUint32(inEdgeOff, true);
      var oldDst = layout.view.getUint32(inEdgeOff + 4, true);
      if (oldSrc >= layout.nodeCount || oldDst >= layout.nodeCount) continue;
      var newSrc = map[oldSrc];
      var newDst = map[oldDst];
      if (newSrc < 0 || newDst < 0) continue;
      outView.setUint32(outEdgeOff, newSrc, true);
      outView.setUint32(outEdgeOff + 4, newDst, true);
      out.set(input.subarray(inEdgeOff + 8, inEdgeOff + EDGE_RECORD_LEN), outEdgeOff + 8);
      degreeOut[newSrc]++;
      degreeIn[newDst]++;
      outEdgeOff += EDGE_RECORD_LEN;
    }

    var nodeOff = prefixLen;
    for (var k = 0; k < selected; k++) {
      outView.setUint32(nodeOff + 24, degreeIn[k], true);
      outView.setUint32(nodeOff + 28, degreeOut[k], true);
      nodeOff += NODE_RECORD_LEN;
    }
    return out;
  };

  function GraphifyHypervisor(options) {
    options = options || {};
    this.wasmUrl = options.wasmUrl || defaultWasmUrl();
    this.exports = null;
    this.memory = null;
    this._initPromise = null;
    this._ready = false;
  }

  GraphifyHypervisor.prototype.init = function () {
    if (this._ready) return Promise.resolve(this);
    if (this._initPromise) return this._initPromise;

    var self = this;
    var url = this.wasmUrl;

    function finish(result) {
      // Both instantiateStreaming() and instantiate(buffer) resolve to
      // `{ module, instance }`; unwrap the actual WebAssembly.Instance.
      var instance = result && result.instance ? result.instance : result;
      var ex = instance && (instance.exports || instance);
      if (!ex || !ex.memory || !ex.wasm_alloc || !ex.graph_load_bin) {
        throw new Error("graphify_wasm.wasm is missing required exports");
      }
      self.exports = ex;
      self.memory = ex.memory;
      self._ready = true;
      return self;
    }

    function fetchBytes() {
      return fetch(url)
        .then(function (response) {
          if (!response.ok) {
            throw new Error("Failed to fetch " + url + " (" + response.status + ")");
          }
          return response.arrayBuffer();
        })
        .then(function (buffer) {
          return WebAssembly.instantiate(buffer, {});
        })
        .then(finish);
    }

    function readLocalFile() {
      if (
        typeof process === "undefined" ||
        !process.versions ||
        !process.versions.node ||
        typeof require !== "function"
      ) {
        return null;
      }
      var filePath = url;
      if (/^file:\/\//i.test(filePath)) {
        try {
          filePath = require("url").fileURLToPath(filePath);
        } catch (_err) {
          /* keep original path */
        }
      }
      var fs = require("fs");
      return Promise.resolve()
        .then(function () {
          return fs.promises.readFile(filePath);
        })
        .then(function (buffer) {
          return WebAssembly.instantiate(buffer, {});
        })
        .then(finish);
    }

    var viaFetch;
    if (typeof fetch === "function") {
      if (typeof WebAssembly.instantiateStreaming === "function") {
        viaFetch = WebAssembly.instantiateStreaming(fetch(url), {})
          .then(finish)
          .catch(fetchBytes);
      } else {
        viaFetch = fetchBytes();
      }
    } else {
      viaFetch = Promise.reject(new Error("fetch is not available"));
    }

    this._initPromise = viaFetch.catch(function (fetchErr) {
      var viaNode = readLocalFile();
      if (viaNode) return viaNode;
      throw fetchErr;
    }).catch(function (err) {
      self._initPromise = null;
      self._ready = false;
      throw err;
    });

    return this._initPromise;
  };

  GraphifyHypervisor.prototype._requireReady = function () {
    if (!this._ready || !this.exports) {
      throw new Error("Hypervisor not initialized; call init() first");
    }
    return this.exports;
  };

  GraphifyHypervisor.prototype._withBytes = function (bytes, callback) {
    var ex = this._requireReady();
    var len = bytes.length;
    var allocLen = Math.max(1, len);
    var ptr = ex.wasm_alloc(allocLen) >>> 0;
    if (!ptr) throw new Error("wasm_alloc failed");
    try {
      if (len > 0) {
        new Uint8Array(this.memory.buffer, ptr, len).set(bytes);
      }
      return callback(ptr, len);
    } finally {
      ex.wasm_free(ptr, allocLen);
    }
  };

  /** Load graph.bin bytes into the WASM guest. Returns 0 on success. */
  GraphifyHypervisor.prototype.loadGraphBin = function (bytes) {
    var input = toUint8Array(bytes);
    var ex = this._requireReady();
    return this._withBytes(input, function (ptr, len) {
      return ex.graph_load_bin(ptr, len) | 0;
    });
  };

  /**
   * Ingest a length-prefixed binary file bundle into the WASM guest, loading
   * the resulting graph into active state and returning a fresh Uint8Array
   * copy of the encoded graph.bin bytes (e.g. for caching in OPFS).
   */
  GraphifyHypervisor.prototype.ingestBundle = function (bundleBytes) {
    var input = toUint8Array(bundleBytes);
    var ex = this._requireReady();
    if (typeof ex.graph_ingest_bundle !== "function") {
      throw new Error("graphify_wasm.wasm does not export graph_ingest_bundle");
    }
    var self = this;
    return this._withBytes(input, function (ptr, len) {
      var packed = ex.graph_ingest_bundle(ptr, len);
      if (packed === 0 || packed === 0n) {
        throw new Error("graph_ingest_bundle failed");
      }
      var value = typeof packed === "bigint" ? packed : BigInt(packed);
      var low = Number(value & 0xffffffffn);
      var high = Number((value >> 32n) & 0xffffffffn);
      if (!low || !high) {
        throw new Error("graph_ingest_bundle returned empty result");
      }
      try {
        return new Uint8Array(self.exports.memory.buffer, high, low).slice();
      } finally {
        ex.wasm_free(high, low);
      }
    });
  };

  GraphifyHypervisor.prototype.nodeCount = function () {
    if (!this._ready) return 0;
    return this.exports.graph_node_count() >>> 0;
  };

  GraphifyHypervisor.prototype.edgeCount = function () {
    if (!this._ready) return 0;
    return this.exports.graph_edge_count() >>> 0;
  };

  GraphifyHypervisor.prototype.communityCount = function () {
    if (!this._ready) return 0;
    return this.exports.graph_community_count() >>> 0;
  };

  GraphifyHypervisor.prototype.stepLayout = function (steps) {
    var ex = this._requireReady();
    ex.graph_step_layout((steps == null ? 1 : steps) >>> 0);
  };

  /** Select a node by dense index; negative clears selection. Returns 0 on success. */
  GraphifyHypervisor.prototype.selectNode = function (nodeId) {
    if (!this._ready || typeof this.exports.graph_select_node !== "function") return -1;
    return this.exports.graph_select_node(nodeId | 0) | 0;
  };

  /**
   * Hit-test a canvas position and select the nearest node under it.
   * Returns the dense node id on success or -1 when nothing was hit.
   */
  GraphifyHypervisor.prototype.pickNode = function (px, py, width, height, zoom, panX, panY) {
    if (!this._ready || typeof this.exports.graph_pick_node !== "function") return -1;
    return this.exports.graph_pick_node(
      Math.fround(px == null ? 0.0 : px),
      Math.fround(py == null ? 0.0 : py),
      width >>> 0,
      height >>> 0,
      Math.fround(zoom == null ? 1.0 : zoom),
      Math.fround(panX == null ? 0.0 : panX),
      Math.fround(panY == null ? 0.0 : panY)
    ) | 0;
  };

  /**
   * Render the graph into WASM memory and copy rgba8888 pixels into a
   * caller-provided ImageData. Returns true if pixels were written.
   */
  GraphifyHypervisor.prototype.renderToImageData = function (width, height, zoom, panX, panY, imageData) {
    var ex = this._requireReady();
    var w = width >>> 0;
    var h = height >>> 0;
    if (!w || !h) return false;
    var ptr = ex.graph_render_rgba(
      w,
      h,
      Math.fround(zoom == null ? 1.0 : zoom),
      Math.fround(panX == null ? 0.0 : panX),
      Math.fround(panY == null ? 0.0 : panY)
    ) >>> 0;
    if (!ptr) return false;
    var byteLength = w * h * 4;
    var pixels = new Uint8Array(this.memory.buffer, ptr, byteLength);
    if (imageData && imageData.data) {
      if (imageData.width !== w || imageData.height !== h) return false;
      imageData.data.set(pixels);
      return true;
    }
    return pixels;
  };

  /** Render and return an independent rgba8888 Uint8ClampedArray copy. */
  GraphifyHypervisor.prototype.renderRgba = function (width, height, zoom, panX, panY) {
    var pixels = this.renderToImageData(width, height, zoom, panX, panY, null);
    if (!pixels) return null;
    return new Uint8ClampedArray(pixels);
  };

  /**
   * Run a query and return the parsed JSON result, or null if unavailable.
   * The guest returns `(ptr << 32) | len` as an unsigned 64-bit integer.
   */
  GraphifyHypervisor.prototype.queryJson = function (term, depth, budget) {
    var ex = this._requireReady();
    var self = this;
    var utf8 = new TextEncoder().encode(String(term == null ? "" : term));
    var text = this._withBytes(utf8, function (ptr, len) {
      var packed = ex.graph_query_json(
        ptr,
        len,
        (depth == null ? 2 : depth) >>> 0,
        (budget == null ? 256 : budget) >>> 0
      );
      if (packed === 0 || packed === 0n) return null;
      var value = typeof packed === "bigint" ? packed : BigInt(packed);
      var low = Number(value & 0xffffffffn);
      var high = Number((value >> 32n) & 0xffffffffn);
      if (!low || !high) return null;
      var bytes = new Uint8Array(self.exports.memory.buffer, high, low);
      var result = new TextDecoder().decode(bytes);
      ex.wasm_free(high, low);
      return result;
    });
    if (!text) return null;
    try {
      return JSON.parse(text);
    } catch (_err) {
      return null;
    }
  };

  /** Decode a guest-allocated `(ptr << 32) | len` JSON result. */
  GraphifyHypervisor.prototype._decodePackedJson = function (packed) {
    if (packed === 0 || packed === 0n) return null;
    var ex = this._requireReady();
    var self = this;
    var value = typeof packed === "bigint" ? packed : BigInt(packed);
    var low = Number(value & 0xffffffffn);
    var high = Number((value >> 32n) & 0xffffffffn);
    if (!low || !high) return null;
    var bytes = new Uint8Array(self.exports.memory.buffer, high, low);
    var text = new TextDecoder().decode(bytes);
    ex.wasm_free(high, low);
    try {
      return JSON.parse(text);
    } catch (_err) {
      return null;
    }
  };

  /** Return the top-degree god nodes as parsed JSON. */
  GraphifyHypervisor.prototype.godNodesJson = function (limit) {
    if (!this._ready || typeof this.exports.graph_god_nodes_json !== "function") return null;
    var packed = this.exports.graph_god_nodes_json((limit == null ? 10 : limit) >>> 0);
    return this._decodePackedJson(packed);
  };

  /** Return explanatory info (metadata, degree, connections) for one node. */
  GraphifyHypervisor.prototype.nodeJson = function (nodeId) {
    if (!this._ready || typeof this.exports.graph_node_json !== "function") return null;
    var packed = this.exports.graph_node_json(nodeId | 0);
    return this._decodePackedJson(packed);
  };

  /**
   * Hit-test a canvas position without changing selection and return
   * lightweight node metadata `{id, label, file_path, degree, community}`
   * or null when nothing is under the cursor.
   */
  GraphifyHypervisor.prototype.hoverNode = function (px, py, width, height, zoom, panX, panY) {
    if (!this._ready || typeof this.exports.graph_hover_node !== "function") return null;
    var packed = this.exports.graph_hover_node(
      Math.fround(px == null ? 0.0 : px),
      Math.fround(py == null ? 0.0 : py),
      width >>> 0,
      height >>> 0,
      Math.fround(zoom == null ? 1.0 : zoom),
      Math.fround(panX == null ? 0.0 : panX),
      Math.fround(panY == null ? 0.0 : panY)
    );
    return this._decodePackedJson(packed);
  };

  /**
   * Find the shortest path between `srcId` and `dstId`, highlight it in the
   * renderer when found, and return the parsed JSON result.
   */
  GraphifyHypervisor.prototype.pathJson = function (srcId, dstId) {
    if (!this._ready || typeof this.exports.graph_path_json !== "function") return null;
    var packed = this.exports.graph_path_json(srcId >>> 0, dstId >>> 0);
    return this._decodePackedJson(packed);
  };

  /** Clear any active shortest-path highlight. Returns 0 on success. */
  GraphifyHypervisor.prototype.clearPath = function () {
    if (!this._ready || typeof this.exports.graph_clear_path !== "function") return -1;
    return this.exports.graph_clear_path() | 0;
  };

  /** Return the top communities by node count with palette hex colors. */
  GraphifyHypervisor.prototype.communitiesJson = function (limit) {
    if (!this._ready || typeof this.exports.graph_communities_json !== "function") return null;
    var packed = this.exports.graph_communities_json((limit == null ? 20 : limit) >>> 0);
    return this._decodePackedJson(packed);
  };

  /**
   * Filter the rendered subset to `communityId`, or pass -1 to show all
   * communities. Returns 0 on success.
   */
  GraphifyHypervisor.prototype.setCommunityFilter = function (communityId) {
    if (!this._ready || typeof this.exports.graph_set_community_filter !== "function") return -1;
    return this.exports.graph_set_community_filter(communityId | 0) | 0;
  };

  function getStorageManager() {
    if (typeof navigator !== "undefined" && navigator.storage) return navigator.storage;
    if (root && root.navigator && root.navigator.storage) return root.navigator.storage;
    return null;
  }

  GraphifyHypervisor.prototype._opfsRoot = function () {
    var storage = getStorageManager();
    if (!storage || typeof storage.getDirectory !== "function") {
      return Promise.reject(new Error("OPFS is not supported in this browser"));
    }
    return storage.getDirectory();
  };

  /** Persist graph.bin into the Origin Private File System. */
  GraphifyHypervisor.prototype.saveGraphBin = function (bytes) {
    var input = toUint8Array(bytes);
    return this._opfsRoot().then(function (dir) {
      return dir.getFileHandle(OPFS_FILE, { create: true });
    }).then(function (handle) {
      return handle.createWritable();
    }).then(function (writable) {
      return writable.write(input).then(function () {
        return writable.close();
      });
    });
  };

  /** Restore graph.bin from OPFS, resolving null if the cache is missing. */
  GraphifyHypervisor.prototype.loadGraphBinFromOpfs = function () {
    return this._opfsRoot().then(function (dir) {
      return dir.getFileHandle(OPFS_FILE);
    }).then(function (handle) {
      return handle.getFile();
    }).then(function (file) {
      return file.arrayBuffer();
    }).then(function (buffer) {
      return new Uint8Array(buffer);
    }).catch(function (err) {
      if (err && (err.name === "NotFoundError" || err.name === "TypeMismatchError")) {
        return null;
      }
      throw err;
    });
  };

  GraphifyHypervisor.prototype.deleteGraphBinFromOpfs = function () {
    return this._opfsRoot().then(function (dir) {
      if (typeof dir.removeEntry !== "function") return undefined;
      return dir.removeEntry(OPFS_FILE).catch(function (err) {
        if (err && err.name === "NotFoundError") return undefined;
        throw err;
      });
    });
  };

  GraphifyHypervisor.OPFS_FILE = OPFS_FILE;
  root.GraphifyHypervisor = GraphifyHypervisor;

  if (typeof module !== "undefined" && module.exports) {
    module.exports = GraphifyHypervisor;
  }
})(typeof globalThis !== "undefined" ? globalThis : self);
