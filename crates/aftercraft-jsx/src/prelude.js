// Aftercraft ExtendScript compatibility layer (ES5 style, mirrors After Effects' object model).
var __logs = [];
var $ = {
  writeln: function (s) { __logs.push(String(s)); },
  write: function (s) { __logs.push(String(s)); },
  global: this
};
function alert(s) { __logs.push("alert: " + s); }

function Property(name, value) {
  this.name = name;
  this.value = value;
  this.keys = [];
}
Property.prototype.setValue = function (v) { this.value = v; this.keys = []; };
Property.prototype.setValueAtTime = function (t, v) {
  for (var i = 0; i < this.keys.length; i++) {
    if (this.keys[i].time === t) { this.keys[i].value = v; return; }
  }
  this.keys.push({ time: t, value: v });
  this.keys.sort(function (a, b) { return a.time - b.time; });
};
Property.prototype.setValuesAtTimes = function (ts, vs) {
  for (var i = 0; i < ts.length; i++) this.setValueAtTime(ts[i], vs[i]);
};
Object.defineProperty(Property.prototype, "numKeys", {
  get: function () { return this.keys.length; }
});

function Layer(comp, name, color, size) {
  this.containingComp = comp;
  this.name = name;
  this.color = color;
  this.size = size;
  this.inPoint = 0;
  this.outPoint = comp.duration;
  this.transform = {
    position: new Property("Position", [comp.width / 2, comp.height / 2]),
    opacity: new Property("Opacity", 100)
  };
  var t = this.transform;
  t.property = function (n) {
    if (n === "Position") return t.position;
    if (n === "Opacity") return t.opacity;
    return null;
  };
}
Layer.prototype.property = function (n) {
  if (n === "Transform") return this.transform;
  return this.transform.property(n);
};
Layer.prototype.remove = function () {
  var l = this.containingComp.__layers;
  var i = l.indexOf(this);
  if (i >= 0) l.splice(i, 1);
  this.containingComp.numLayers = l.length;
};

function CompItem(name, w, h, pa, dur, fps) {
  this.name = name; this.width = w; this.height = h;
  this.pixelAspect = pa; this.duration = dur; this.frameRate = fps;
  this.__layers = [];
  this.numLayers = 0;
  var self = this;
  this.layers = {
    addSolid: function (color, lname, lw, lh, lpa, ldur) {
      var L = new Layer(self, lname, color, [lw, lh]);
      if (ldur) L.outPoint = ldur;
      self.__layers.unshift(L); // AE: new layers go on top (index 1)
      self.numLayers = self.__layers.length;
      return L;
    },
    byName: function (n) {
      for (var i = 0; i < self.__layers.length; i++)
        if (self.__layers[i].name === n) return self.__layers[i];
      return null;
    }
  };
}
CompItem.prototype.layer = function (i) {
  if (typeof i === "string") return this.layers.byName(i);
  return this.__layers[i - 1];
};

var app = {
  version: "Aftercraft 0.1",
  beginUndoGroup: function () {},
  endUndoGroup: function () {},
  newProject: function () { app.project = __makeProject(); return app.project; }
};
function __makeProject() {
  var p = { name: "Untitled Project", __comps: [], activeItem: null, save: function () {} };
  p.numItems = 0;
  p.items = {
    addComp: function (name, w, h, pa, dur, fps) {
      var c = new CompItem(name, w, h, pa, dur, fps);
      p.__comps.push(c);
      p.numItems = p.__comps.length;
      p.activeItem = c;
      return c;
    }
  };
  p.item = function (i) { return p.__comps[i - 1]; };
  return p;
}
app.project = __makeProject();

function __export() {
  var comps = [];
  var src = app.project.__comps;
  for (var i = 0; i < src.length; i++) {
    var c = src[i], layers = [];
    for (var j = 0; j < c.__layers.length; j++) {
      var l = c.__layers[j];
      layers.push({
        name: l.name, color: l.color, size: l.size,
        position: { value: l.transform.position.value, keys: l.transform.position.keys },
        opacity: { value: l.transform.opacity.value, keys: l.transform.opacity.keys },
        in_point: l.inPoint, out_point: l.outPoint
      });
    }
    comps.push({ name: c.name, width: c.width, height: c.height,
                 duration: c.duration, fps: c.frameRate, layers: layers });
  }
  return JSON.stringify({ project: { name: app.project.name, comps: comps }, logs: __logs });
}
