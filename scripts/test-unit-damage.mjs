// Run: node --test scripts/test-unit-damage.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import * as THREE from '../web/three.module.js';

function installCanvasStub() {
  if (globalThis.document) return;
  const noop = () => {};
  const gradient = () => ({ addColorStop: noop });
  const ctx = (canvas) => ({
    fillStyle: '#000',
    strokeStyle: '#000',
    lineWidth: 1,
    lineCap: 'butt',
    lineJoin: 'miter',
    globalAlpha: 1,
    createRadialGradient: gradient,
    createLinearGradient: gradient,
    fillRect: noop,
    clearRect: noop,
    beginPath: noop,
    closePath: noop,
    moveTo: noop,
    lineTo: noop,
    arc: noop,
    ellipse: noop,
    fill: noop,
    stroke: noop,
    save: noop,
    restore: noop,
    translate: noop,
    rotate: noop,
    scale: noop,
    setLineDash: noop,
    getImageData: (_x, _y, w, h) => ({
      width: w || canvas.width || 1,
      height: h || canvas.height || 1,
      data: new Uint8ClampedArray((w || canvas.width || 1) * (h || canvas.height || 1) * 4),
    }),
    putImageData: noop,
  });
  globalThis.document = {
    createElement(tag) {
      if (tag !== 'canvas') return {};
      const canvas = { width: 0, height: 0 };
      canvas.getContext = () => ctx(canvas);
      return canvas;
    },
  };
  if (!globalThis.window) {
    globalThis.window = { matchMedia: () => ({ matches: false }) };
  }
}

installCanvasStub();
const { unitMesh, buildingMesh, BattlefieldRenderer } = await import('../web/renderer.js');
const { ModelDamage, sootVariant } = await import('../web/damage.js');
const { CombatEffects } = await import('../web/combat-effects.js');
const { surfaceY } = await import('../web/terrain-damage.js');

function makeDamageMaterials() {
  const sootCache = new Map();
  return {
    soot: (material, structure) => {
      if (!sootCache.has(material)) sootCache.set(material, sootVariant(material, structure));
      return sootCache.get(material);
    },
    rubble: new THREE.MeshStandardMaterial({ color: 0xffffff }),
  };
}

function makeCamera() {
  const camera = new THREE.OrthographicCamera(-25, 25, 45, -45, .1, 300);
  camera.position.set(0, 110, 95);
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld();
  return camera;
}

test('vehicles and emplacements loosen and detach exterior parts as health drops', () => {
  const materials = makeDamageMaterials();
  const tank = unitMesh({ kind: 'tank', team: 'player' });
  assert.ok(tank.userData.turret, 'tank model should keep its turret pivot');
  assert.ok(Array.isArray(tank.userData.breakable) && tank.userData.breakable.length >= 10,
    'tank should register breakable exterior parts');
  for (const entry of tank.userData.breakable) {
    assert.ok(entry.spans.length > 0, `part ${entry.id} should track vertex spans`);
    assert.ok(entry.size.x > 0 && entry.size.y > 0 && entry.size.z > 0, `part ${entry.id} should have positive bounds`);
  }

  const tankDamage = new ModelDamage(tank, 'vehicle', materials, { kind: 'tank' });
  tankDamage.update(.88, { x: -10, z: 0 });
  assert.equal(tankDamage.wounds.length, 1, 'first hit (<100% HP) should immediately open a wound');
  const firstDrop = tankDamage.takeDetached();
  assert.ok(firstDrop.length >= 1, 'first wound on tank should detach at least one part');
  assert.ok(tankDamage.scars.length >= 1, 'detaching a vehicle part should leave an exposed internal scar');
  for (const part of firstDrop) {
    assert.ok(Number.isFinite(part.origin.x) && Number.isFinite(part.origin.y) && Number.isFinite(part.origin.z));
    assert.ok(part.size.length() > 0);
    assert.equal(typeof part.color, 'number');
  }

  tankDamage.update(.18, { x: -10, z: 0 });
  const secondDrop = tankDamage.takeDetached();
  assert.ok(secondDrop.length >= 1, 'critical tank should detach more parts');

  const detachedEntries = tankDamage.breakable.filter(e => e.state === 2);
  assert.ok(detachedEntries.length >= 2);
  for (const entry of detachedEntries) {
    for (const span of entry.spans) {
      const { position, soot } = span.mesh.geometry.attributes;
      for (let i = span.start; i < span.start + span.count; i++) {
        assert.ok(Math.abs(position.getX(i) - entry.at.x * .65) < 1e-4);
        assert.ok(Math.abs(position.getY(i) - entry.at.y) < 1e-4);
        assert.ok(Math.abs(position.getZ(i) - entry.at.z * .65) < 1e-4);
        assert.equal(soot.getX(i), 1);
      }
    }
  }

  const looseEntries = tankDamage.breakable.filter(e => e.state === 1);
  assert.ok(looseEntries.length >= 1, 'damaged tank should leave at least one remaining part crooked/loose');
  for (const entry of looseEntries) {
    let displaced = false;
    for (const span of entry.spans) {
      const part = tankDamage.partByMesh.get(span.mesh);
      const { position, soot } = span.mesh.geometry.attributes;
      for (let i = span.start; i < span.start + span.count; i++) {
        assert.ok(soot.getX(i) >= .479, 'loose part should carry scorched/bent soot');
        const dist = Math.hypot(
          position.getX(i) - part.rest[i * 3],
          position.getY(i) - part.rest[i * 3 + 1],
          position.getZ(i) - part.rest[i * 3 + 2],
        );
        if (dist > .02) displaced = true;
      }
    }
    assert.ok(displaced, `loose part ${entry.id} vertices should be tilted away from rest`);
  }

  const collector = unitMesh({ kind: 'collector', team: 'enemy' });
  assert.ok(collector.userData.hopper, 'collector should keep its hopper pivot');
  const collectorDamage = new ModelDamage(collector, 'vehicle', materials, { kind: 'collector' });
  collectorDamage.update(.2, { x: 8, z: -4 });
  assert.ok(collectorDamage.takeDetached().length >= 2, 'critical collector should shed parts');
  assert.ok(collectorDamage.scars.length >= 2, 'critical collector should create internal scars');

  const demo = unitMesh({ kind: 'demolition', team: 'player' });
  const demoDamage = new ModelDamage(demo, 'vehicle', materials, { kind: 'demolition' });
  demoDamage.update(.2, { x: 6, z: 6 });
  assert.ok(demoDamage.takeDetached().length >= 2, 'critical demolition truck should shed parts');
  assert.ok(demoDamage.scars.length >= 2);

  const gun = buildingMesh({ kind: 'emplacement', team: 'player' });
  const gunDamage = new ModelDamage(gun, 'emplacement', materials, { kind: 'emplacement' });
  gunDamage.update(.2, { x: 0, z: -8 });
  assert.ok(gunDamage.takeDetached().length >= 2, 'critical anti-tank gun should shed parts');
  assert.ok(gunDamage.scars.length >= 2);

  const depot = buildingMesh({ kind: 'ore_depot', team: 'player' });
  assert.ok(depot.userData.orePile, 'ore depot should attach an instanced ore pile');
  assert.equal(depot.userData.orePile.userData.decoration, true, 'ore pile should be marked as decoration');
  const depotDamage = new ModelDamage(depot, 'emplacement', materials, { kind: 'ore_depot' });
  depotDamage.update(.2, { x: 0, z: -8 });
  assert.ok(depotDamage.takeDetached().length >= 2, 'critical ore depot should shed parts');
  assert.ok(depotDamage.scars.length >= 2);
});

test('CombatEffects simulates typed bouncing fallen parts, bouncing electric sparks, and ribbon arcs', () => {
  const scene = new THREE.Scene();
  const foliage = {
    grass: { meshes: [], spots: [] },
    trees: { trunks: null, meshes: [], spots: [] },
  };
  const effects = new CombatEffects(scene, false, foliage);
  const camera = makeCamera();
  try {
    const piece = effects.dropPart({
      origin: new THREE.Vector3(2, 1.5, 0),
      shape: 'plate',
      outX: 1,
      outZ: 0,
      size: new THREE.Vector3(.12, .36, 1.45),
      color: 0x3267c8,
    });
    const wheel = effects.dropPart({ origin: new THREE.Vector3(0, 1, 0), shape: 'wheel', size: new THREE.Vector3(.36, 1, 1) });
    const helmet = effects.dropPart({ origin: new THREE.Vector3(1, 1.7, 0), shape: 'helmet', size: new THREE.Vector3(.68, .25, .68) });
    const rod = effects.dropPart({ origin: new THREE.Vector3(-1, 2, 0), shape: 'rod', size: new THREE.Vector3(.08, .08, 1.1) });
    assert.equal(effects.fallenBatches.plate.mesh.count, 1);
    assert.equal(effects.fallenBatches.wheel.mesh.count, 1);
    assert.equal(effects.fallenBatches.helmet.mesh.count, 1);
    assert.equal(effects.fallenBatches.rod.mesh.count, 1);
    assert.equal(effects.fallenPieces.length, 4);
    assert.ok(wheel.sx === wheel.sz && helmet.sx === helmet.sz && rod.sx < rod.sz);

    let bounced = false;
    let prevVy = piece.vy;
    for (let i = 0; i < 50; i++) {
      effects.update(.05, camera);
      if (piece.moving && prevVy < 0 && piece.vy > 0) bounced = true;
      prevVy = piece.vy;
    }
    assert.ok(bounced, 'fallen part should bounce off the ground');
    assert.equal(effects.fallenPieces.length, 0, 'fallen parts should settle after bouncing');
    const matrix = new THREE.Matrix4();
    piece.mesh.getMatrixAt(piece.slot, matrix);
    const expectedFloor = surfaceY(piece.x, piece.z) + piece.sy * .5;
    assert.ok(Math.abs(matrix.elements[13] - expectedFloor) < 1e-3,
      `settled part Y (${matrix.elements[13]}) should rest on terrain (${expectedFloor})`);

    effects.electricSpark({ x: 0, y: 1.1, z: 0 }, 1);
    assert.ok(effects.arcs.length >= 2, 'electricSpark should spawn 2-3 volumetric branching 3D arcs');
    assert.ok(effects.arcs[0].group.isGroup, 'arcs should use volumetric ribbon mesh groups');
    const electricParticles = effects.glow.particles.filter(p => p.type === 'electric');
    assert.ok(electricParticles.length >= 10, 'electricSpark should emit electric sparks');
    assert.ok(electricParticles.every(p => p.bounces === 2), 'electric sparks should bounce');

    let sparkBounced = false;
    const sparkPrevVy = new Map(electricParticles.map(p => [p, p.vy]));
    for (let i = 0; i < 25; i++) {
      effects.update(.04, camera);
      for (const p of electricParticles) {
        if (sparkPrevVy.get(p) < 0 && p.vy > 0) sparkBounced = true;
        sparkPrevVy.set(p, p.vy);
      }
    }
    assert.ok(sparkBounced, 'at least one electric spark should bounce on the ground');
    assert.equal(effects.arcs.length, 0, 'short-lived electric arcs should expire');

    effects.electricSpark({ x: 1, y: 1.0, z: 1 }, 1);
    assert.ok(effects.arcs.length >= 2);
    effects.clear();
    assert.equal(effects.arcs.length, 0);
    for (const pool of Object.values(effects.fallenBatches)) assert.equal(pool.mesh.count, 0);
    assert.equal(effects.fallenPieces.length, 0);
  } finally {
    effects.dispose();
  }
});

function dressings(model) {
  const result = [];
  model.traverse(child => { if (child.isMesh && child.userData.bandages) result.push(child); });
  return result;
}

test('wounded infantry gain progressive bandages, splints, crutches, and shed gear', () => {
  const materials = makeDamageMaterials();
  const soldier = unitMesh({ kind: 'soldier', team: 'player' });
  const soldierDamage = new ModelDamage(soldier, 'infantry', materials, { kind: 'soldier', list: -.09 });

  soldierDamage.update(.88, { x: 0, z: -5 });
  assert.equal(soldierDamage.wounds.length, 1, 'first hit (<100% HP) should open wound 1 and bandage infantry');
  assert.ok(dressings(soldier).some(m => m.parent === soldier.userData.rig.legs[0].shin));
  const stage1Count = dressings(soldier).length;
  assert.ok(stage1Count >= 4, 'wound 1 should attach leg bandage, bleed pad, tourniquet, and brow wrap');
  const firstDetached = soldierDamage.takeDetached().map(p => p.id);
  assert.ok(firstDetached.includes('pack-roll'), 'wound 1 should knock off pack-roll');
  const helmet = soldierDamage.breakable.find(e => e.id === 'helmet');
  assert.equal(helmet.state, 1, 'wound 1 should knock soldier helmet askew');
  for (const child of dressings(soldier)) {
    assert.ok(child.position.x <= 0.19, 'stage 1 leg wrap should sit on the favored left leg (list < 0)');
  }

  soldierDamage.update(.45, { x: 0, z: -5 });
  assert.equal(soldierDamage.wounds.length, 2);
  const stage2Count = dressings(soldier).length;
  assert.ok(stage2Count > stage1Count, 'damaged soldier should gain full head bandage, chest sash, forearm wrap, and trauma pouch');
  const secondDetached = soldierDamage.takeDetached().map(p => p.id);
  assert.ok(secondDetached.includes('helmet'), 'damaged soldier helmet should blow off to reveal crown bandage');
  assert.equal(helmet.state, 2);
  const backpack = soldierDamage.breakable.find(e => e.id === 'backpack');
  assert.equal(backpack.state, 1, 'damaged soldier backpack should loosen');

  soldierDamage.update(.2, { x: 0, z: -5 });
  assert.equal(soldierDamage.wounds.length, 3);
  const stage3Count = dressings(soldier).length;
  assert.ok(stage3Count > stage2Count, 'critical soldier should gain leg splint and crutch');
  const thirdDetached = soldierDamage.takeDetached().map(p => p.id);
  assert.ok(thirdDetached.includes('backpack'), 'critical soldier backpack should fly off');
  assert.equal(backpack.state, 2);

  const colors = new Set(dressings(soldier).map(m => m.material.color.getHex()));
  for (const expected of [0xe2dbc8, 0x961816, 0x251d17, 0xb07d4b]) {
    assert.ok(colors.has(expected), `expected wounded accessory color 0x${expected.toString(16)}`);
  }
  for (const child of dressings(soldier)) {
    assert.equal(child.userData.bandages, true);
    assert.equal(child.geometry.attributes.soot, undefined, 'bandages must stay clean of soot shader attribute');
  }

  const rocket = unitMesh({ kind: 'rocket', team: 'enemy' });
  const rocketDamage = new ModelDamage(rocket, 'infantry', materials, { kind: 'rocket', list: .09 });
  rocketDamage.update(.88, { x: 0, z: 5 });
  assert.ok(rocketDamage.takeDetached().some(p => p.id === 'kneepad-r'), 'rocket wound 1 should knock off favored knee pad');
  rocketDamage.update(.45, { x: 0, z: 5 });
  assert.ok(rocketDamage.takeDetached().some(p => p.id === 'shoulder-l'), 'rocket wound 2 should blow off left shoulder armor');
  rocketDamage.update(.2, { x: 0, z: 5 });
  assert.ok(rocketDamage.takeDetached().some(p => p.id === 'helmet-crest'), 'rocket wound 3 should blow off helmet crest');
  assert.ok(dressings(rocket).length >= 12, 'critical rocket trooper should wear full wounded gear');
  for (const child of dressings(rocket)) {
    assert.ok(child.position.y < 1.65, `rocket trooper should not wear bandages on closed helmet (y=${child.position.y})`);
    assert.ok(child.position.x < .45, `rocket trooper accessories should clear right shoulder pod (x=${child.position.x})`);
  }
});

test('building and unit meshes carry valid UVs and textured materials while preserving faction colors', () => {
  const structures = ['command', 'refinery', 'factory', 'barracks', 'emplacement', 'ore_depot'];
  for (const kind of structures) {
    const model = buildingMesh({ kind, team: 'player' });
    let meshCount = 0;
    let texturedCount = 0;
    model.traverse(obj => {
      if (!obj.isMesh || obj.userData.decoration) return;
      meshCount++;
      const { position, uv } = obj.geometry.attributes;
      assert.ok(uv, `${kind} mesh should have uv attribute`);
      assert.equal(uv.count, position.count, `${kind} uv count should match position count`);
      let nonZero = false;
      for (let i = 0; i < uv.array.length; i++) {
        assert.ok(Number.isFinite(uv.array[i]), `${kind} uv coordinate should be finite`);
        if (Math.abs(uv.array[i]) > 1e-4) nonZero = true;
      }
      assert.ok(nonZero, `${kind} uvs should not all be zero`);
      if (obj.material.map && obj.material.bumpMap) texturedCount++;
    });
    assert.ok(meshCount >= 3, `${kind} should build multiple material meshes`);
    assert.equal(texturedCount, meshCount, `all structural meshes of ${kind} should carry diffuse and bump maps`);
  }

  const units = ['tank', 'collector', 'demolition', 'soldier', 'rocket'];
  for (const kind of units) {
    const model = unitMesh({ kind, team: 'enemy' });
    let meshCount = 0;
    let texturedCount = 0;
    const hexColors = new Set();
    model.traverse(obj => {
      if (!obj.isMesh || obj.userData.decoration) return;
      meshCount++;
      const { position, uv } = obj.geometry.attributes;
      assert.ok(uv, `${kind} mesh should have uv attribute`);
      assert.equal(uv.count, position.count, `${kind} uv count should match position count`);
      if (obj.material.map && obj.material.bumpMap) texturedCount++;
      hexColors.add(obj.material.color.getHex());
    });
    assert.ok(meshCount >= 3, `${kind} should build multiple material meshes`);
    assert.ok(texturedCount >= meshCount - 2, `${kind} meshes should carry diffuse and bump maps (excluding emissive lamps/skin)`);
    assert.ok(hexColors.has(0xc63227), `${kind} should preserve enemy faction accent color 0xc63227`);
  }
});

// Exercise the real snapshot, animation, damage and particle paths without a GPU.
function motionScene(t, kind, team = 'player') {
  const scene = new THREE.Scene();
  const effects = new CombatEffects(scene, false, {
    grass: { meshes: [], spots: [] }, trees: { trunks: null, meshes: [], spots: [] },
  });
  const renderer = Object.assign(Object.create(BattlefieldRenderer.prototype), {
    scene, camera: makeCamera(), combatEffects: effects, point: new THREE.Vector3(),
    container: {}, productionQueues: { update() {}, reset() {} }, renderer: { render() {} },
    entities: new Map(), oreFields: new Map(), siteMarkers: new Map(), depotConveyors: new Map(),
  });
  renderer.reset();
  t.after(() => { renderer.reset(); effects.dispose(); });
  const unit = kind !== 'emplacement';
  const item = { id: 1, team, kind, x: 0, z: 5, hp: 100, max_hp: 100 };
  if (unit) item.state = 'attack';
  else item.facing = -Math.PI / 2;
  const snapshot = { time: 0, outcome: 'playing', units: unit ? [item] : [], buildings: unit ? [] : [item], ore: [], shots: [] };
  function advance(dt) {
    snapshot.time += dt;
    renderer.update(snapshot);
  }
  advance(0);
  const entity = renderer.entities.get(unit ? 'u1' : 'b1');
  return { renderer, snapshot, advance, effects, entity, item, model: entity.group.children[0] };
}

test('alternating steps plant under load, follow distance and settle without drifting', t => {
  for (const kind of ['soldier', 'rocket']) {
    const { advance, entity, item, model } = motionScene(t, kind);
    const { legs, body } = model.userData.rig;
    const foot = i => legs[i].boot.localToWorld(new THREE.Vector3(0, 0, 0));
    const stride = kind === 'rocket' ? 2.45 : 2.7;
    const move = fraction => { item.z -= stride * fraction; advance(stride * fraction / 6); };
    move(.25);
    move(.25);
    const planted = foot(0);
    assert.ok(Math.abs(planted.y - surfaceY(item.x, item.z)) < .01);
    assert.ok(foot(1).y > planted.y + .2);
    move(.07);
    assert.ok(foot(0).distanceTo(planted) < .01, 'the planted boot holds its ground');
    move(.25);
    move(.25);
    assert.ok(foot(0).y > foot(1).y + .2, 'the other boot takes the load');
    const gait = entity.gait;
    advance(.4); advance(.4);
    assert.equal(entity.gait, gait);
    for (const i of [0, 1]) assert.ok(Math.abs(foot(i).y - surfaceY(item.x, item.z)) < .001);
    const idle = body.rotation.x;
    advance(.1);
    assert.notEqual(body.rotation.x, idle, 'breathing continues while idle');
    item.state = 'garrison'; advance(.05);
    item.state = 'attack'; item.x = 2; advance(.05);
    assert.equal(entity.speed, 0);
    item.z += 12; advance(.1);
    assert.equal(entity.gait, gait, 'a placement jump cannot create a step');
  }
});

test('first shots use the posed muzzle, react once, settle, and reset on rewind', t => {
  for (const kind of ['soldier', 'rocket', 'tank', 'emplacement']) {
    const { renderer, advance, snapshot, model, effects } = motionScene(t, kind, 'enemy');
    const { rig, slide, muzzles, turret } = model.userData;
    const shot = { id: 1, source_id: 1, source_is_unit: kind !== 'emplacement', x: 0, z: 5, source_y: 1.6,
      kind: kind === 'emplacement' ? 'tank' : kind, target_is_unit: true, target_id: 9, target_x: 15, target_z: 5, target_y: 1 };
    snapshot.shots.push(shot);
    const travel = () => {
      if (slide) return slide.position.z;
      rig.arms.updateMatrix();
      return new THREE.Vector3(0, kind === 'rocket' ? 1.48 : 1.3, 0).applyMatrix4(rig.arms.matrix).z;
    };
    advance(.02);
    const fired = travel();
    assert.ok(fired > .04, kind);
    const start = effects.projectiles[0].start;
    assert.ok(start.x > .7 && Math.abs(start.z - 5) < 1, 'faces the new target immediately');
    assert.ok(muzzles.some(m => m.getWorldPosition(new THREE.Vector3()).distanceTo(start) < 1e-6));
    if (turret) assert.equal(turret.position.z, -.1, 'turret stays on its pivot');
    advance(0);
    assert.equal(effects.projectiles.length, 1);
    assert.equal(travel(), fired);
    advance(.065);
    assert.ok(travel() < fired, 'an old shot cannot restart recoil');
    advance(.4);
    assert.ok(Math.abs(travel()) < .001);
    assert.equal(effects.projectiles.length, 0);
    snapshot.shots = [];
    advance(-snapshot.time);
    assert.equal(renderer.lastShotId, 0);
    assert.equal(effects.time, 0);
    assert.equal(effects.glow.particles.length, 0);
  }
});

test('long frames show a flash even for a missing shooter, without replaying on redraw', t => {
  const { snapshot, advance, effects } = motionScene(t, 'soldier');
  snapshot.shots = [{ id: 1, source_id: 42, source_is_unit: true, kind: 'soldier', x: 0, z: 0, source_y: 1,
    target_is_unit: true, target_id: 1, target_x: 0, target_z: 5, target_y: 1 }];
  advance(.4);
  const flashes = () => effects.glow.particles.filter(p => p.type === 'flash' && p.z < 2);
  assert.equal(flashes().length, 1);
  advance(0);
  assert.equal(flashes().length, 1);
  advance(.1);
  assert.equal(flashes().length, 0);
});

test('reduced motion keeps facing and game positions with quiet joints and no kick', t => {
  for (const kind of ['soldier', 'rocket', 'tank']) {
    const { item, entity, model, snapshot, advance, effects } = motionScene(t, kind);
    effects.reducedMotion.matches = true;
    item.z -= 1;
    advance(.2);
    assert.equal(entity.group.position.z, item.z);
    const { rig, slide } = model.userData;
    if (rig) assert.equal(rig.body.rotation.x, 0);
    snapshot.shots = [{ id: 1, source_id: 1, source_is_unit: true, kind, x: 0, z: 4, source_y: 1,
      target_is_unit: true, target_id: 6, target_x: -15, target_z: 4, target_y: 1 }];
    advance(.02);
    assert.equal((slide || rig.arms).position.z, 0);
    assert.ok(effects.projectiles[0].start.x < -.7);
  }
});

test('resuming a walk after firing keeps the same pose across a redraw', t => {
  const { item, snapshot, advance, model } = motionScene(t, 'soldier');
  snapshot.shots = [{ id: 1, source_id: 1, source_is_unit: true, kind: item.kind, x: 0, z: 5, source_y: 1,
    target_is_unit: true, target_id: 6, target_x: -15, target_z: 5, target_y: 1 }];
  advance(.02);
  item.z -= .45;
  advance(.07);
  const { arms } = model.userData.rig;
  const before = arms.getWorldQuaternion(new THREE.Quaternion());
  advance(0);
  assert.ok(before.angleTo(arms.getWorldQuaternion(new THREE.Quaternion())) < 1e-6);
});

test('a close hit retains its muzzle flash and impact without a backward trail', t => {
  const { effects, snapshot, advance } = motionScene(t, 'tank');
  const sounds = [];
  effects.sound = name => sounds.push(name);
  snapshot.shots = [{ id: 1, source_id: 1, source_is_unit: true, kind: 'tank', x: 0, z: 5, source_y: 1.6,
    target_is_unit: true, target_id: 6, target_x: 0, target_z: 2.7, target_y: 1 }];
  advance(.035);
  const projectile = effects.projectiles[0];
  assert.ok(projectile.start.z < projectile.end.z);
  assert.equal(projectile.visible, false);
  assert.equal(effects.tracers.streaks.geometry.instanceCount, 0);
  assert.equal(effects.glow.particles.filter(p => p.type === 'flash').length, 1);
  advance(.12);
  assert.deepEqual(sounds, ['cannon', 'impact']);
});

test('a limp keeps thigh straps attached, the planted boot still and the crutch above ground', t => {
  for (const kind of ['soldier', 'rocket']) for (const side of [-1, 1]) {
    const { entity, model, item, advance } = motionScene(t, kind);
    const { legs } = model.userData.rig;
    entity.list = entity.damage.list = side * .1;
    item.hp = 20;
    for (let i = 0; i < 6; i++) advance(.4);
    const leg = legs[side < 0 ? 0 : 1];
    const straps = dressings(model).filter(m => m.material.color.getHex() === 0x251d17 && m.position.x * side > 0);
    assert.ok(straps.some(m => m.parent === leg.thigh));
    assert.ok(straps.some(m => m.parent === leg.shin));
    const crutch = dressings(model).find(m => m.geometry.type === 'CylinderGeometry' && m.geometry.parameters.height > 1);
    let planted = 0, previous;
    for (let i = 0; i < 90; i++) {
      item.z -= .055; advance(1 / 60);
      const floor = surfaceY(item.x, item.z);
      assert.ok(new THREE.Box3().setFromObject(crutch, true).min.y >= floor - .005);
      const foot = leg.boot.localToWorld(new THREE.Vector3());
      // Measure contact during steady motion, excluding the initial weight
      // transfer and the first small lift as the swinging foot leaves the soil.
      if (i > 6 && Math.abs(foot.y - floor) < 1e-7) {
        if (previous) { assert.ok(foot.distanceTo(previous) < .002); planted++; }
        previous = foot;
      } else previous = null;
    }
    assert.ok(planted > 6, 'the injured foot must take weight during each cycle');
  }
});

test('ore stays embedded below knee height as it depletes and releases its instances', t => {
  const { renderer, snapshot, advance } = motionScene(t, 'soldier');
  const deposit = { id: 1, x: -10, z: 15, amount: 100, max_amount: 100 };
  snapshot.ore.push(deposit);
  advance(.1);
  const field = renderer.oreFields.get(deposit.id);
  const chunks = field.children.find(child => child.isInstancedMesh);
  const ground = surfaceY(deposit.x, deposit.z);
  for (const amount of [100, 25, 1]) {
    deposit.amount = amount;
    advance(.1);
    const bounds = new THREE.Box3().setFromObject(chunks);
    assert.ok(bounds.min.y < ground && bounds.max.y > ground);
    assert.ok(bounds.max.y < ground + .3);
  }
  let disposed = false;
  chunks.addEventListener('dispose', () => { disposed = true; });
  deposit.amount = 0;
  advance(.1);
  assert.equal(renderer.oreFields.size, 0);
  assert.ok(disposed);
});

test('both bases lose real assemblies facing the hit, with exposed contacts at half health', () => {
  for (const team of ['player', 'enemy']) for (const kind of ['command', 'refinery', 'barracks', 'factory']) {
    const model = buildingMesh({ kind, team });
    model.position.set(13, 0, -8);
    const parts = model.userData.breakable;
    assert.ok(parts.length >= 8 && new Set(parts.map(p => p.id)).size === parts.length);
    assert.ok(parts.every(p => p.spans.length && p.parent === model.children[0]));
    assert.ok(model.children[0].children.length <= 12, 'structural draws are batched by finish');
    const damage = new ModelDamage(model, 'structure', makeDamageMaterials(), { kind });
    const from = { x: 2, z: -8 };
    assert.deepEqual(damage.update(1, from), []);
    assert.equal(damage.parts, null);
    damage.update(.96, from);
    const [first] = damage.takeDetached();
    assert.ok(first.origin.x < model.position.x, team + ' ' + kind);
    assert.ok(parts.some(p => p.state === 1), 'the impact buckles a neighboring assembly');
    assert.equal(damage.circuit, null);
    assert.ok(damage.halfZ < 3.5, 'extended lane markings do not change rubble bounds');
    const wound = damage.update(.8, { x: 24, z: -8 })[0];
    const [other] = damage.takeDetached();
    assert.ok(other.origin.x > model.position.x);
    assert.equal(other.geometry.attributes.position.count, wound.assembly.spans.reduce((n, span) => n + span.count, 0));
    damage.update(.51, from);
    assert.equal(damage.circuit, null);
    damage.update(.5, from);
    const { circuit } = damage;
    assert.equal(circuit.state, 2);
    const vertices = new THREE.Vector3();
    for (const terminal of circuit.terminals) {
      // The cylinder cap center deforms with the roof. Arc endpoints must
      // actually be on those caps, not at their old rest coordinates.
      assert.ok(damage.parts.some(({ mesh }) => {
        const { position } = mesh.geometry.attributes;
        for (let i = 0; i < position.count; i++) {
          if (vertices.fromBufferAttribute(position, i).distanceTo(terminal) < 1e-4) return true;
        }
      }));
    }
    damage.update(.25, from);
    assert.equal(parts.filter(p => p.state === 2).length, 6);
    assert.equal(damage.rubble.count, 18);
    assert.equal(damage.takeDetached().length, 4);
    assert.equal(damage.update(.24, from).length, 0);
    assert.equal(damage.takeDetached().length, 0);
    for (const { mesh } of damage.parts) {
      const { position, normal } = mesh.geometry.attributes;
      assert.ok(position.array.every(Number.isFinite) && normal.array.every(Number.isFinite));
    }
  }
});

function facility(id, kind, team = 'player') {
  return { id, kind, team, hp: 100, max_hp: 100, x: kind === 'barracks' ? -10 : 10,
    z: (kind === 'refinery' ? 50 : 43) * (team === 'player' ? 1 : -1),
    construction_time: 0, construction_remaining: 0 };
}

test('exit lights follow visible production and releases, including paused redraws and rewind', t => {
  const { renderer, snapshot, advance, effects } = motionScene(t, 'soldier');
  const barracks = facility(2, 'barracks'), factory = facility(3, 'factory', 'enemy');
  const refinery = facility(4, 'refinery', 'enemy');
  snapshot.buildings.push(barracks, factory, refinery);
  renderer.reset();
  factory.construction_time = 25; factory.construction_remaining = 5;
  advance(0);
  const exit = id => renderer.entities.get('b' + id).group.children[0].userData.exit;
  const foot = exit(2), vehicle = exit(3);
  assert.ok(!foot.lights.visible && !vehicle.lights.visible, 'no departure on the first frame');
  assert.ok(!vehicle.lane.visible && foot.lane.visible);
  assert.ok(foot.lane.position.z < 0 && vehicle.lane.position.z > 0);
  factory.construction_remaining = 0;
  snapshot.units.push({ ...snapshot.units[0], id: 5, team: 'enemy', kind: 'collector', x: 6.5, z: -50, state: 'harvest' });
  const soldier = { ...snapshot.units[0], id: 6, state: 'garrison', garrison: 2 };
  snapshot.units.push(soldier);
  advance(.1);
  assert.ok(vehicle.lane.visible && !vehicle.lights.visible && !foot.lights.visible);
  soldier.state = 'gather'; soldier.garrison = null;
  advance(0);
  assert.ok(foot.lights.visible && !vehicle.lights.visible);
  assert.equal(foot.lights.count, 2);
  advance(.26);
  assert.equal(foot.lights.count, 4);
  advance(0);
  assert.equal(foot.lights.count, 4);
  effects.reducedMotion.matches = true;
  snapshot.units.push({ ...snapshot.units[0], id: 7, team: 'enemy', kind: 'tank' });
  advance(.1);
  assert.ok(vehicle.lights.visible && vehicle.lights.count === 6);
  for (let i = 0; i < 5; i++) advance(.3);
  assert.ok(!foot.lights.visible && !vehicle.lights.visible);
  advance(-snapshot.time);
  assert.ok(!exit(2).lights.visible && !exit(3).lights.visible);
});

test('building arcs connect the posts, large sections settle and reset frees the geometry', t => {
  const { renderer, snapshot, advance, effects } = motionScene(t, 'soldier');
  const factory = facility(2, 'factory');
  snapshot.buildings.push(factory);
  factory.hp = 25;
  advance(.4);
  const { damage } = renderer.entities.get('b2');
  assert.equal(effects.sections.length, 6);
  assert.equal(effects.arcs.length, 1, 'a long frame still shows a new short circuit');
  const start = new THREE.Vector3(), end = new THREE.Vector3();
  damage.locateCircuit(start, end);
  const ribbon = effects.arcs[0].group.children[1].geometry.attributes.position;
  const midpoint = (a, b) => new THREE.Vector3().fromBufferAttribute(ribbon, a)
    .lerp(new THREE.Vector3().fromBufferAttribute(ribbon, b), .5);
  assert.ok(start.distanceTo(midpoint(0, 1)) < .001);
  // A ribbon segment has two perpendicular quads, each made of two triangles.
  const finalSegment = 5 * 12;
  assert.ok(end.distanceTo(midpoint(finalSegment + 2, finalSegment + 4)) < .001);
  const first = effects.sections[0];
  const pos = first.mesh.position.clone();
  advance(0);
  assert.ok(first.mesh.position.equals(pos));
  for (let i = 0; i < 50; i++) advance(.05);
  for (const part of effects.sections) {
    assert.equal(part.moving, false);
    const floor = new THREE.Box3().setFromObject(part.mesh, true).min.y;
    assert.ok(Math.abs(floor - surfaceY(part.x, part.z)) < .001);
  }
  let disposed = 0;
  first.mesh.geometry.addEventListener('dispose', () => disposed++);
  renderer.reset();
  assert.equal(disposed, 1);
  assert.equal(effects.sections.length, 0);
  assert.equal(effects.arcs.length, 0);
});

test('lethal hits shed parts even on unfinished buildings and rebuilds start clean', t => {
  const { renderer, snapshot, effects, advance } = motionScene(t, 'soldier');
  const building = facility(3, 'barracks');
  building.construction_time = 15; building.construction_remaining = 12;
  snapshot.buildings.push(building);
  advance(.1);
  effects.reducedMotion.matches = true;
  const original = renderer.entities.get('b3').group.children[0];
  const height = original.scale.y;
  snapshot.buildings.length = 0;
  advance(.1);
  assert.ok(original.scale.y < height);
  const [wreck] = effects.remains;
  let released = false;
  wreck.shell.addEventListener('dispose', () => { released = true; });
  assert.ok(wreck.folding.length > 0);
  for (const mesh of wreck.folding) {
    assert.ok(mesh.morphTargetInfluences[0] > 0 && mesh.morphTargetInfluences[0] < 1);
    assert.ok(mesh.geometry.morphAttributes.position[0].array.every(Number.isFinite));
    assert.ok(mesh.geometry.attributes.color.array.every(Number.isFinite));
  }
  assert.equal(effects.sections.length, 2);
  assert.equal(effects.fallenPieces.length, 0);
  assert.equal(original.userData.exit.lights.parent, null);
  const rebuilt = facility(4, 'barracks');
  snapshot.buildings.push(rebuilt);
  advance(.1);
  assert.equal(renderer.entities.get('b4').damage.parts, null);
  rebuilt.hp = 20;
  advance(.1);
  assert.equal(effects.arcs.length, 0, 'reduced motion suppresses electrical flashes');
  assert.equal(effects.fallenPieces.length, 0);
  for (let i = 0; i < 26; i++) advance(.4);
  assert.equal(effects.remains.length, 0);
  assert.ok(released);
});

test('sustained fire from each flank opens all six breaches on that side', () => {
  for (const kind of ['command', 'refinery', 'barracks', 'factory']) {
    for (const [x, z] of [[-1, 0], [1, 0], [0, -1], [0, 1], [-10, -5], [-8, -10]]) {
      const model = buildingMesh({ kind, team: 'player' });
      const damage = new ModelDamage(model, 'structure', makeDamageMaterials());
      damage.update(.2, { x, z });
      const parts = damage.takeDetached();
      assert.equal(parts.length, 6);
      for (const part of parts) {
        assert.ok(x * part.origin.x + z * part.origin.z > 0, kind + ' lost ' + part.id);
      }
    }
  }
});

test('both exit light strips clear the roof in the gameplay camera', () => {
  const away = makeCamera().getWorldDirection(new THREE.Vector3()).negate();
  for (const team of ['player', 'enemy']) for (const kind of ['factory', 'barracks']) {
    const model = buildingMesh({ team, kind });
    model.updateMatrixWorld();
    const { lights } = model.userData.exit;
    const matrix = new THREE.Matrix4();
    for (let i = 0; i < 6; i++) {
      lights.getMatrixAt(i, matrix);
      const lamp = new THREE.Vector3().setFromMatrixPosition(matrix);
      const ray = new THREE.Raycaster(lamp.clone().addScaledVector(away, 20), away.clone().negate(), 0, 20);
      assert.equal(ray.intersectObject(model.children[0], true).length, 0, team + ' ' + kind + ' lamp ' + i);
    }
  }
});

test('a long frame does not extend the flight or range of heavy debris', t => {
  const { effects } = motionScene(t, 'soldier');
  const camera = makeCamera();
  const landing = dt => {
    const piece = effects.dropSection({
      geometry: new THREE.BoxGeometry(.8, 2.3, .24),
      origin: new THREE.Vector3(2, 3, 44), outX: 1, outZ: 0,
    });
    piece.vx = 4.2; piece.vy = 3.2;
    for (let i = 0; i < Math.round(2.4 / dt); i++) effects.update(dt, camera);
    assert.equal(piece.moving, false);
    return piece.mesh.position;
  };
  assert.ok(landing(.4).distanceTo(landing(1 / 60)) < .01);
});

test('the final collapse follows the hit even after every panel on that flank is gone', () => {
  for (const team of ['player', 'enemy']) {
    const model = buildingMesh({ team, kind: 'command' });
    model.position.set(-20, 0, 40);
    const damage = new ModelDamage(model, 'structure', makeDamageMaterials());
    const from = { x: -9, z: 40 };
    damage.update(.2, from);
    const original = damage.parts.map(({ mesh }) => mesh.geometry);
    let released = 0;
    for (const geometry of original) geometry.addEventListener('dispose', () => released++);
    damage.collapse(from);
    assert.equal(released, original.length);
    let near = 0, far = 0, n = 0, m = 0;
    for (const { mesh } of damage.parts) {
      assert.ok(!original.includes(mesh.geometry));
      const { position } = mesh.geometry.attributes;
      const [fold] = mesh.geometry.morphAttributes.position;
      for (let i = 0; i < position.count; i++) {
        const x = position.getX(i) * (team === 'player' ? 1 : -1);
        const y = position.getY(i);
        if (y < 1 || Math.abs(x) < 1.5) continue;
        if (x > 0) { near -= fold.getY(i) / y; n++; }
        else { far -= fold.getY(i) / y; m++; }
      }
    }
    assert.ok(near / n > far / m, team);
  }
});

function incoming(kind, id = 1) {
  return { id, kind, source_is_unit: true, source_id: id + 10, x: -16, z: 5, source_y: 1.5,
    target_is_unit: true, target_id: 1, target_x: 0, target_z: 5, target_y: 1.1 };
}

test('a moving vehicle takes the hit on its near face, in sync with the first arrival', t => {
  const { snapshot, item, entity, advance, effects } = motionScene(t, 'tank');
  const sounds = [];
  effects.sound = (...args) => sounds.push(args);
  item.hp = 80;
  snapshot.shots = [incoming('rocket'), incoming('tank', 2)];
  advance(.055);
  const [rocket, shell] = effects.projectiles;
  assert.ok(shell.end.x < -.75 && shell.normal.x < -.8, 'near face of the hull');
  assert.equal(entity.hp.userData.fill.scale.x, .8);
  assert.equal(entity.damage.wounds.length, 0);
  assert.equal(entity.hitAt, shell.arrival);
  assert.ok(rocket.arrival > shell.arrival);
  assert.ok(rocket.head.y > rocket.start.y && shell.head.y > shell.start.y);
  assert.equal(effects.tracers.rockets.count, 1);
  const z = shell.end.z;
  item.z += .4;
  snapshot.shots.push(incoming('rocket', 3));
  advance(.04);
  assert.equal(entity.hitAt, shell.arrival, 'a later volley cannot defer the damage');
  assert.equal(shell.end.z, z + .4);
  advance(shell.arrival - effects.time + .001);
  assert.ok(entity.damage.wounds.length);
  assert.deepEqual(sounds.at(-1), ['impact', shell.end.x, shell.end.z, { size: 1, surface: 'metal' }]);
  assert.ok(effects.glow.particles.some(p => p.type === 'spark' && p.vx < 0 && p.stretch > 1));
  assert.ok(effects.ground.marks.some(mark => mark.z === shell.end.z));
  const calls = sounds.length;
  advance(0);
  assert.equal(sounds.length, calls);
});

test('rocket smoke is spaced in the world and a placement jump or garrison breaks tracking', t => {
  for (const hide of [false, true]) {
    const { effects, item, snapshot, advance } = motionScene(t, 'soldier');
    snapshot.shots = [incoming('rocket')];
    advance(.15);
    const [p] = effects.projectiles, end = p.end.clone();
    const smoke = effects.smoke.particles.filter(p => p.axis);
    assert.ok(smoke.length >= 5);
    assert.ok(smoke.some(p => p.age > .1));
    if (hide) item.state = 'garrison';
    else item.x = 8;
    advance(.04);
    item.state = 'attack';
    item.x = 1;
    advance(.04);
    assert.ok(p.end.equals(end));
    assert.ok(smoke.every(p => p.x < -8), 'old smoke was not dragged along with the target');
    advance(.25);
    assert.equal(effects.projectiles.length, 0);
    assert.equal(effects.tracers.rockets.count, 0);
  }
});

test('a late shot in a long frame enters flight while an earlier shot keeps its last streak', t => {
  const { snapshot, effects, advance } = motionScene(t, 'soldier');
  const sounds = [];
  effects.sound = (name, x, z, options) => sounds.push([name, options?.surface]);
  snapshot.shots = [{ ...incoming('soldier'), time: .05 }, { ...incoming('rocket', 2), time: .37 }];
  advance(.4);
  assert.equal(effects.projectiles.length, 1);
  assert.ok(effects.projectiles[0].head.x < -12);
  assert.equal(effects.tracers.streaks.geometry.instanceCount, 2);
  assert.deepEqual(sounds.at(-1), ['strike', 'soft']);
  assert.ok(effects.glow.particles.some(p => p.type === 'flash' && p.x > -1 && p.age === 0));
  advance(0);
  assert.equal(effects.tracers.streaks.geometry.instanceCount, 2);
  assert.equal(sounds.length, 3);
  advance(.02);
  assert.equal(effects.tracers.streaks.geometry.instanceCount, 1);
});

test('a lethal volley joins outstanding shots into one immediate destruction cue', t => {
  const { snapshot, renderer, effects, advance } = motionScene(t, 'tank');
  const sounds = [];
  effects.sound = name => sounds.push(name);
  snapshot.shots = [incoming('rocket')];
  advance(.065);
  snapshot.shots.push(incoming('tank', 2), incoming('soldier', 3));
  snapshot.units = [];
  advance(.02);
  assert.equal(renderer.entities.size, 0);
  assert.equal(effects.tracers.streaks.geometry.instanceCount, 3);
  assert.equal(effects.projectiles.length, 0);
  assert.equal(effects.remains.length, 1);
  advance(.4);
  assert.deepEqual(sounds, ['rocket', 'cannon', 'rifle', 'wreck']);
});

test('a building contact uses the facade, masonry audio and a single delayed damage reaction', t => {
  const { renderer, snapshot, effects, advance } = motionScene(t, 'soldier');
  const target = { ...facility(2, 'factory'), x: 0, z: 5, hp: 91, max_hp: 100 };
  snapshot.buildings.push(target);
  snapshot.shots = [{ ...incoming('tank'), target_is_unit: false, target_id: 2, target_y: 2 }];
  let surface;
  effects.sound = (name, x, z, options) => { surface = options?.surface; };
  advance(.02);
  const [p] = effects.projectiles;
  assert.ok(p.end.x < -1.5);
  assert.equal(effects.sections.length, 0);
  advance(.2);
  assert.equal(surface, 'masonry');
  assert.equal(effects.sections.length, 1);
  assert.equal(renderer.entities.get('b2').damage.wounds.length, 1);
});

test('reduced motion retains the two core cues without secondary flashes, shake or exhaust', t => {
  const { snapshot, item, effects, advance } = motionScene(t, 'tank');
  effects.reducedMotion.matches = true;
  item.hp = 91;
  snapshot.shots = [incoming('rocket')];
  advance(.4);
  assert.equal(effects.shake, 0);
  assert.equal(effects.arcs.length, 0);
  assert.equal(effects.smoke.particles.length, 0);
  assert.equal(effects.glow.particles.length, 2);
  assert.ok(effects.glow.particles.every(p => p.type === 'flash' && p.opacity < 1));
  assert.equal(effects.fallenPieces.length, 0);
  item.hp = 75;
  snapshot.shots = [incoming('tank', 2)];
  advance(.16);
  advance(.04);
  assert.equal(effects.fallenPieces.length, 0);
  assert.equal(effects.ground.clods.length, 0);
  assert.ok(effects.ground.marks.length > 0);
});

test('crossing the critical threshold does not start a fire or limp before arrival', t => {
  const { snapshot, item, entity, effects, advance } = motionScene(t, 'tank');
  item.hp = 80;
  advance(.04);
  item.hp = 20;
  snapshot.shots = [incoming('rocket')];
  advance(.2);
  assert.equal(entity.hp.userData.fill.scale.x, .2);
  assert.equal(entity.hurt, 0);
  assert.ok(!effects.glow.particles.some(p => p.type === 'flame'));
  advance(.2);
  assert.ok(entity.hurt > 0);
  assert.ok(effects.glow.particles.some(p => p.type === 'flame'));
});

test('compact volleys bound GPU batches, reserve flash slots and release everything on reset', () => {
  const scene = new THREE.Scene();
  const effects = new CombatEffects(scene, true, {
    grass: { meshes: [], spots: [] }, trees: { trunks: null, meshes: [], spots: [] },
  });
  const camera = makeCamera();
  const { streaks, rockets } = effects.tracers;
  const count = scene.children.length;
  for (let i = 0; i < effects.glow.capacity; i++) effects.emit('flame', new THREE.Vector3(1, 1, 1));
  for (let i = 0; i < effects.shotLimit; i++) effects.fire(incoming('rocket', i));
  assert.equal(effects.fire(incoming('rocket', 999)), effects.time, 'overflow cannot block model damage');
  effects.update(.12, camera);
  assert.equal(scene.children.length, count);
  assert.equal(streaks.geometry.instanceCount, effects.shotLimit);
  assert.equal(rockets.count, effects.shotLimit);
  assert.equal(effects.glow.particles.filter(p => p.priority).length, effects.shotLimit);
  assert.ok(effects.smoke.particles.length <= effects.smoke.capacity);
  effects.clear();
  assert.equal(streaks.geometry.instanceCount + rockets.count + effects.projectiles.length, 0);
  let disposed = 0;
  for (const mesh of [streaks, rockets]) mesh.geometry.addEventListener('dispose', () => disposed++);
  effects.dispose();
  assert.equal(disposed, 2);
  assert.equal(streaks.parent, null);
  assert.equal(rockets.parent, null);
});
