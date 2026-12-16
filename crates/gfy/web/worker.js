/*
 * Graphify Web Worker bridge.
 *
 * Runs the WASM hypervisor off the main thread. The worker is deliberately
 * dependency-free and speaks a small request/response message protocol so the
 * main thread can swap between direct and worker-backed execution.
 *
 * Protocol:
 *   -> { id, type: "init", wasmUrl? }
 *   -> { id, type: "load", buffer }                  // ArrayBuffer or Uint8Array
 *   -> { id, type: "stats" }
 *   -> { id, type: "step", steps }
 *   -> { id, type: "select", nodeId }
 *   -> { id, type: "query", term, depth, budget }
 *   -> { id, type: "render", width, height, zoom, panX, panY }
 *   <- { id, ok: true, result } | { id, ok: false, error }
 */
"use strict";

if (typeof importScripts === "function") {
  importScripts("./hypervisor.js");
}

var workerScope = typeof self !== "undefined" ? self : globalThis;
var HypervisorCtor = workerScope.GraphifyHypervisor;

if (!HypervisorCtor && typeof require === "function") {
  HypervisorCtor = require("./hypervisor.js");
}

var hypervisor = null;

function ensureHypervisor(message) {
  if (!hypervisor) {
    if (!HypervisorCtor) {
      throw new Error("GraphifyHypervisor is not available in this worker");
    }
    hypervisor = new HypervisorCtor({ wasmUrl: message.wasmUrl || "./graphify_wasm.wasm" });
  }
  return hypervisor;
}

function handle(message) {
  var type = message && message.type;
  if (type === "init") {
    var hv = ensureHypervisor(message);
    if (message.wasmUrl) hv.wasmUrl = message.wasmUrl;
    return hv.init().then(function () {
      return { ready: true };
    });
  }

  if (type === "ping") {
    return { pong: true };
  }

  if (type === "opfs-save") {
    return ensureHypervisor(message).saveGraphBin(message.bytes);
  }
  if (type === "opfs-restore") {
    return ensureHypervisor(message).loadGraphBinFromOpfs().then(function (bytes) {
      return bytes ? bytes.buffer : null;
    });
  }

  var instance = ensureHypervisor(message);
  if (!instance._ready) {
    return instance.init().then(function () {
      return handle(message);
    });
  }

  switch (type) {
    case "load": {
      var bytes = message.buffer;
      if (bytes && !(bytes instanceof Uint8Array)) {
        bytes = new Uint8Array(bytes);
      }
      var status = instance.loadGraphBin(bytes);
      if (status !== 0) {
        throw new Error("graph_load_bin failed with status " + status);
      }
      return {
        status: status,
        nodes: instance.nodeCount(),
        edges: instance.edgeCount(),
        communities: instance.communityCount()
      };
    }
    case "stats":
      return {
        nodes: instance.nodeCount(),
        edges: instance.edgeCount(),
        communities: instance.communityCount()
      };
    case "step":
      instance.stepLayout(message.steps == null ? 1 : message.steps);
      return { stepped: message.steps == null ? 1 : message.steps };
    case "select":
      return { status: instance.selectNode(message.nodeId) };
    case "hover":
      return instance.hoverNode(
        message.px,
        message.py,
        message.width,
        message.height,
        message.zoom,
        message.panX,
        message.panY
      );
    case "path":
      return instance.pathJson(message.srcId, message.dstId);
    case "clearPath":
      return { status: instance.clearPath() };
    case "communities":
      return instance.communitiesJson(message.limit);
    case "setCommunityFilter":
      return { status: instance.setCommunityFilter(message.communityId) };
    case "query":
      return instance.queryJson(message.term, message.depth, message.budget);
    case "render": {
      var pixels = instance.renderRgba(
        message.width,
        message.height,
        message.zoom,
        message.panX,
        message.panY
      );
      if (!pixels) return { pixels: null };
      return { pixels: pixels, width: message.width, height: message.height };
    }
    default:
      throw new Error("Unknown worker message type: " + type);
  }
}

function reply(id, ok, payload) {
  if (ok) {
    var message = { id: id, ok: true, result: payload };
    var transfer = [];
    if (payload && payload.pixels && payload.pixels.buffer) {
      transfer.push(payload.pixels.buffer);
    } else if (payload instanceof ArrayBuffer) {
      transfer.push(payload);
    }
    workerScope.postMessage(message, transfer);
  } else {
    workerScope.postMessage({
      id: id,
      ok: false,
      error: payload && payload.message ? payload.message : String(payload)
    });
  }
}

if (typeof workerScope.addEventListener === "function") {
  workerScope.addEventListener("message", function (event) {
    var message = event.data || {};
    var id = message.id;
    Promise.resolve()
      .then(function () {
        return handle(message);
      })
      .then(function (result) {
        reply(id, true, result);
      })
      .catch(function (err) {
        reply(id, false, err);
      });
  });
}

if (typeof module !== "undefined" && module.exports) {
  module.exports = { handle: handle };
}
