// `__rollipop_require__.z(id, mode)` returns the deferred namespace object of module `id`, for
// `import defer * as ns` and `import.defer()`. `mode` is omitted for an ESM module, `0` for
// Babel interop and `1` for Node interop of a CommonJS module. Each operation with a string key
// other than `then` evaluates the module and forwards to its namespace. A symbol key and `then`
// evaluate nothing, and `then` is always absent. Each module and mode has one object.
// See internal-docs/rollipop-import-defer/implementation.md
var __rollipop_deferred_ns = {};
__rollipop_require__.z = function(id, mode) {
  var cacheKey = (mode === undefined ? '' : mode) + ':' + id;
  var cached = __rollipop_deferred_ns[cacheKey];
  if (cached !== undefined) return cached;
  var ns;
  function load() {
    if (ns !== undefined) return ns;
    var value = mode === undefined ? __rollipop_require__(id) : __rollipop_require__.i(id, mode);
    // A module that is still evaluating (a cycle) is read through to its partial exports, as an
    // eager import is. The namespace is kept only once the module finished loading.
    if (__rollipop_module_cache[id].loaded === true) ns = value;
    return value;
  }
  function deferred(key) {
    return typeof key === 'string' && key !== 'then';
  }
  function own(value, key) {
    return value != null && __rollipop_require__.o(value, key);
  }
  var target = Object.create(null);
  if (typeof Symbol !== 'undefined' && Symbol.toStringTag) {
    Object.defineProperty(target, Symbol.toStringTag, { value: 'Deferred Module', configurable: true });
  }
  return (__rollipop_deferred_ns[cacheKey] = new Proxy(target, {
    get: function(t, key) {
      if (!deferred(key)) return t[key];
      var value = load();
      return own(value, key) ? value[key] : undefined;
    },
    has: function(t, key) {
      return deferred(key) ? own(load(), key) : key in t;
    },
    getOwnPropertyDescriptor: function(t, key) {
      if (!deferred(key)) return Object.getOwnPropertyDescriptor(t, key);
      var value = load();
      return own(value, key)
        ? { value: value[key], writable: true, enumerable: true, configurable: true }
        : undefined;
    },
    ownKeys: function(t) {
      var value = load();
      var keys = value != null ? Object.getOwnPropertyNames(value) : [];
      var result = [];
      for (var i = 0; i < keys.length; i++) if (keys[i] !== 'then') result.push(keys[i]);
      return result.concat(Object.getOwnPropertySymbols(t));
    },
    set: function() {
      return false;
    },
    defineProperty: function() {
      return false;
    },
    deleteProperty: function(t, key) {
      return deferred(key) ? !own(load(), key) : delete t[key];
    },
    setPrototypeOf: function(t, proto) {
      return proto === null;
    }
  }));
};
