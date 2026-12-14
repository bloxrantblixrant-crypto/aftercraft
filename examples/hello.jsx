app.beginUndoGroup("Hello Aftercraft");
var comp = app.project.items.addComp("Main", 1920, 1080, 1, 5, 30);

var bg = comp.layers.addSolid([0.08, 0.09, 0.12], "Background", 1920, 1080, 1);

var box = comp.layers.addSolid([0.95, 0.45, 0.2], "Orange Box", 300, 300, 1);
var pos = box.property("Transform").property("Position");
pos.setValueAtTime(0, [300, 540]);
pos.setValueAtTime(2.5, [960, 300]);
pos.setValueAtTime(5, [1620, 540]);
box.property("Opacity").setValueAtTime(0, 0);
box.property("Opacity").setValueAtTime(1, 100);

$.writeln("Built comp '" + comp.name + "' with " + comp.numLayers + " layers");
app.endUndoGroup();
