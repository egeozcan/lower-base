import * as THREE from './three.module.js';

// Buildings face local -Z. The two sides share the same assemblies, including
// the wiring underneath the removable switchgear covers.
export function buildFacility(kind, body, tracker, { box, cylinder, mat, ...paint }) {
  const block = (...args) => box(body, ...args);
  const drum = (...args) => cylinder(body, ...args);
  const section = (id, build, options) => {
    const start = body.children.length;
    build();
    tracker.attach(id, body.children.slice(start), options);
  };
  const amber = mat(0xe9a332, 0, 0, .66, .35, 'trim');
  const lamp = mat(0xffda93, 0xffae4a, 1.15, .45, .2, 'steel');
  const { steel, dark, edge } = paint;
  // The posts stay attached to the deck when the outer casing breaks away.
  function switchgear(id, x, y, z) {
    block(.83, .14, 1.35, x, y, z, dark);
    block(.12, .09, 1.25, x, y + .09, z, amber);
    const contacts = [-.46, .46].map(offset => {
      drum(.105, .13, .22, x, y + .16, z + offset, amber);
      return new THREE.Vector3(x, y + .27, z + offset);
    });
    section(id, () => {
      block(.87, .28, 1.39, x, y + .2, z, edge);
      block(.75, .08, 1.28, x, y + .36, z, steel);
      for (let i = -2; i <= 2; i++) block(.59, .08, .11, x, y + .41, z + i * .21, dark);
    }, { contacts });
  }
  const kit = { body, block, drum, section, switchgear, amber, lamp, ...paint };
  if (kind === 'factory') factory(kit);
  if (kind === 'barracks') barracks(kit);
  if (kind === 'command') commandCenter(kit);
  if (kind === 'refinery') refinery(kit);
}

// Keep the insignia integral to the roof, with identical corners so the
// painted surface bends with the panel. Always read it from the map camera.
function roofPanel({ body, block, stencil }, w, d, y, z) {
  const roof = block(w, .14, d, 0, y, z, stencil, -body.rotation.y);
  const { uv, normal } = roof.geometry.attributes;
  for (let i = 0; i < uv.count; i++) if (normal.getY(i) < .9) uv.setXY(i, 0, 0);
  roof.geometry.userData.hasUV = true;
}

function factory(kit) {
  const { block, drum, section, switchgear, dark, shadow, steel, armor, edge, glow, lamp, amber, caution, glass } = kit;
  // Exposed running gear sits between inspection rails under the crane.
  block(6.45, .22, 6.1, 0, .13, 0, dark);
  block(3.9, .06, 5.85, 0, .26, 0, shadow);
  block(2.6, .48, 3.22, 0, .72, -.56, steel);
  block(1.63, .28, 2.64, 0, 1.08, -.68, dark);
  for (let i = -2; i <= 2; i++) block(1.7, .14, .16, 0, 1.23, -.83 + i * .42, steel);
  block(4.05, 2.8, .36, 0, 1.64, 2.68, shadow);
  for (const s of [-1, 1]) {
    const x = s * 2.54;
    block(.21, .1, 5.6, s * 1.63, .32, -.18, steel);
    block(.54, .65, 3.16, s * 1.2, .68, -.56, dark);
    for (let i = 0; i < 4; i++) drum(.34, .34, .62, s * 1.2, .66, -1.75 + i * .8, shadow).rotation.z = Math.PI / 2;
    block(1.07, 2.95, 5.75, x, 1.69, .04, shadow);
    block(1.21, .33, 5.92, x, 3.1, .02, edge);
    for (const end of [-1, 1]) {
      const z = end * 1.54;
      block(1.17, 1.82, 2.48, x, 1.32, z, armor);
      block(1.14, .35, 2.34, x, 2.57, z, dark);
      for (let i = -1; i <= 1; i++) block(1.17, .18, .49, x, 2.6, z + i * .7, lamp);
      section('wall-' + s + '-' + end, () => {
        block(.16, 2.23, 2.46, s * 3.08, 1.52, z, glow);
        for (const dz of [-.9, 0, .9]) block(.2, 2.21, .09, s * 3.14, 1.51, z + dz, edge);
      });
      block(1.17, .16, 2.65, x, 3.3, z, glow);
    }
    switchgear('crane-drive-' + s, x, 3.42, s * .54);
    section('exhaust-' + s, () => {
      drum(.43, .47, 1.25, x, 3.91, 2.13, dark, 12);
      drum(.47, .47, .19, x, 4.31, 2.13, steel, 12);
      drum(.35, .35, .09, x, 4.53, 2.13, shadow, 12);
    }, { shape: 'rod' });
    block(.51, 3.33, .51, s * 2.14, 1.87, -1.42, amber);
    block(.55, 1, .55, s * 2.14, .8, -1.42, caution);
    block(.9, .29, .12, x, 2.54, 2.97, lamp);
    section('end-stop-' + s, () => block(.88, .33, .54, x, 3.54, -2.59, caution), { protruding: true });
    section('bumper-' + s, () => block(1.14, .34, .38, x, .5, 2.82, edge), { protruding: true });
    block(.22, 2.52, .26, s * 1.85, 1.65, 2.84, edge);
  }
  block(4.19, .32, 2.77, 0, 3.04, 1.43, dark);
  roofPanel(kit, 3.98, 2.84, 3.25, 1.43);
  // The back wall faces the player. Keep it unmistakably closed, so only
  // the gantry and outward tracks read as a vehicle exit.
  block(3.71, 2.45, .24, 0, 1.54, 2.87, armor);
  block(3.78, .91, .21, 0, 2.29, 2.94, dark);
  for (let i = -3; i <= 3; i++) block(.41, .61, .24, i * .51, 2.31, 2.96, glass);
  for (const s of [-1, 1]) {
    block(1.48, .79, .37, s * .89, 1.02, 2.86, edge);
    for (let i = 0; i < 3; i++) block(1.17, .1, .17, s * .89, .8 + i * .2, 3.03, dark);
  }
  block(3.84, .19, .26, 0, 2.84, 2.94, glow);
  block(5, .47, .43, 0, 3.59, -1.42, amber);
  block(5.15, .09, .59, 0, 3.89, -1.42, amber);
  block(4.16, .12, .54, 0, 3.34, -1.42, dark);
  section('hoist', () => {
    block(1.05, .51, .77, -.53, 3.8, -1.42, shadow);
    block(.91, .21, .81, -.53, 4.15, -1.42, caution);
    for (const x of [-.71, -.35]) drum(.034, .034, 1.01, x, 2.86, -1.42, steel, 5);
    block(.61, .35, .36, -.53, 2.24, -1.42, amber);
  });
}

function barracks(kit) {
  const { block, drum, section, switchgear, dark, steel, armor, glow, edge, lamp, shadow } = kit;
  block(5.7, .27, 5.3, 0, .16, 0, shadow);
  // Two dormitory wings flank a recessed, person-sized passage.
  block(1.63, 2.04, 3.46, 0, 1.3, .65, dark);
  block(1.45, 1.89, .14, 0, 1.21, 2.4, edge);
  section('locker', () => {
    block(.96, 1.24, .33, -.29, .96, 2.47, shadow);
    for (let i = 0; i < 3; i++) block(.67, .075, .14, -.29, 1.12 + i * .13, 2.6, steel);
  });
  for (let i = 0; i < 3; i++) block(1.58, .11, .38, 0, .34 + i * .12, -2.43 + i * .37, steel);
  for (const s of [-1, 1]) {
    const x = s * 1.72;
    block(1.86, 1.94, 4.68, x, 1.23, 0, armor);
    block(.11, .78, 1.51, s * .78, .93, -1.83, dark);
    block(.14, .11, 1.6, s * .78, 1.36, -1.83, steel);
    block(1.78, .22, 4.67, x, 1.03, 0, edge);
    for (const end of [-1, 1]) {
      const z = end * 2.35;
      block(1.76, .64, .12, x, 1.6, z, dark);
      for (let i = -1; i <= 1; i++) block(.42, .39, .14, x + i * .54, 1.59, z, lamp);
      section('awning-' + s + '-' + end, () => {
        block(1.87, .16, .53, x, 2, z, edge).rotation.x = end * .21;
        block(1.89, .13, .16, x, 1.93, z + end * .23, glow);
      }, { protruding: true });
      // A dark lining and separate standing-seam roof sections expose the
      // rafters when the sloping sheets are torn away.
      const pitch = -s * .44;
      block(2.18, .09, 2.4, x, 2.39, end * 1.21, dark).rotation.z = pitch;
      for (const dz of [-.8, 0, .8]) block(2.18, .1, .12, x, 2.46, end * 1.21 + dz, steel).rotation.z = pitch;
      section('roof-' + s + '-' + end, () => {
        block(2.17, .13, 2.39, x, 2.56, end * 1.21, shadow).rotation.z = pitch;
        for (let i = -2; i <= 2; i++) block(2.17, .09, .07, x, 2.65, end * 1.21 + i * .46, armor).rotation.z = pitch;
      });
    }
    block(.27, 2.08, .29, s * .84, 1.33, -2.32, edge);
    block(.23, .35, .21, s * .84, 2.09, -2.46, lamp);
    block(.28, 1.97, 4.93, s * .86, 1.39, .02, edge);
    block(.93, .3, 1.56, s * 1.6, 2.91, -s * 1.56, shadow);
    switchgear('air-unit-' + s, s * 1.6, 3.07, -s * 1.56);
  }
  block(2, .22, 1.52, 0, 2.44, -1.62, glow);
  section('entry-light', () => block(1.75, .12, .12, 0, 2.36, -2.4, lamp), { protruding: true });
  block(2.45, .61, 3.19, 0, 2.67, .82, edge);
  roofPanel(kit, 2.67, 3.22, 3.02, .82);
  drum(.066, .095, 3.94, 2.54, 2.2, -2.37, steel);
  section('pennant', () => {
    block(.83, .78, .06, 2.18, 3.73, -2.39, glow, -.14);
    block(.52, .65, .07, 1.56, 3.74, -2.38, glow, .26);
    block(1.27, .14, .18, 1.9, 3.68, -2.39, armor);
  }, { protruding: true });
}

function commandCenter(kit) {
  const { body, block, drum, section, switchgear, dark, shadow, steel, armor, edge, glow, lamp, glass } = kit;
  block(7.3, .46, 6.6, 0, .24, 0, dark);
  block(6.76, 1.48, 6.02, 0, 1.19, 0, armor);
  block(6.96, .3, 6.1, 0, 1.94, 0, edge);
  block(5.35, .29, 4.23, 0, 2.21, 0, steel);
  block(4.86, 1.17, 3.65, 0, 2.88, 0, dark);
  // Wraparound observation deck, slotted windows and an armored lower level.
  for (const s of [-1, 1]) {
    block(2.42, 1.38, .16, 0, 1.07, s * 3.02, dark);
    block(2.7, .29, .45, 0, 1.79, s * 3.05, glow);
    for (let i = -3; i <= 3; i++) block(.54, .69, .1, i * .65, 2.92, s * 1.84, glass);
    for (let i = -2; i <= 2; i++) block(.1, .69, .56, s * 2.45, 2.92, i * .67, glass);
    for (const end of [-1, 1]) {
      block(1.63, 1.47, .28, s * 2.37, 1.14, end * 2.97, shadow);
      section('buttress-' + s + '-' + end, () => {
        block(1.32, 1.53, .41, s * 2.37, 1.14, end * 3.03, edge);
        block(.87, .21, .22, s * 2.37, 1.4, end * 3.2, lamp);
      });
      block(.87, .29, 1.67, s * 2.93, 2.16, end * 1.63, shadow);
      switchgear('relay-' + s + '-' + end, s * 2.94, 2.32, end * 1.63);
      section('parapet-' + s + '-' + end, () => {
        block(1.49, .24, .38, s * 1.99, 2.22, end * 2.76, glow);
      }, { protruding: true });
    }
  }
  block(5.34, .18, 4.03, 0, 3.51, 0, armor);
  block(5.06, .23, 3.88, 0, 3.69, 0, glow);
  block(3.88, .16, 3.38, 0, 3.81, 0, edge);
  for (const s of [-1, 1]) {
    const x = s * 2.16, z = s * 1.36;
    drum(.27, .33, .45, x, 3.97, z, dark);
    section('aerial-' + s, () => {
      drum(.048, .096, 1.75, x, 5, z, steel);
      for (let i = 0; i < 3; i++) block(.71 - i * .13, .064, .08, x, 5.21 + i * .24, z, dark);
      drum(.08, .08, .17, x, 5.91, z, lamp);
    }, { shape: 'rod', protruding: true });
  }
  // Concave reflector with rolled rim, central feed and three supports.
  drum(.56, .87, .73, 0, 4.19, 0, steel, 12);
  const axis = new THREE.Vector3(.5, 1, .22).normalize();
  const pivot = new THREE.Vector3(0, 4.46, 0);
  const tilt = new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), axis);
  const dish = new THREE.LatheGeometry([[0, .08], [.64, .16], [1.19, .37], [1.59, .66],
    [1.64, .58], [1.22, .28], [.66, .05], [0, -.04]].reverse().map(([x, y]) => new THREE.Vector2(x, y)), 24);
  const bowl = new THREE.Mesh(dish, armor);
  bowl.position.copy(pivot); bowl.quaternion.copy(tilt);
  body.add(bowl);
  const rim = new THREE.Mesh(new THREE.TorusGeometry(1.61, .069, 6, 24), dark);
  rim.position.copy(pivot).addScaledVector(axis, .63);
  rim.quaternion.setFromUnitVectors(new THREE.Vector3(0, 0, 1), axis);
  body.add(rim);
  const focus = pivot.clone().addScaledVector(axis, 1.46);
  const receiver = drum(.15, .26, .47, ...focus.toArray(), dark);
  receiver.quaternion.copy(tilt);
  for (let i = 0; i < 3; i++) {
    const angle = i * Math.PI * 2 / 3;
    const foot = new THREE.Vector3(1.49 * Math.cos(angle), .59, 1.49 * Math.sin(angle)).applyQuaternion(tilt).add(pivot);
    const mid = foot.clone().lerp(focus, .5);
    const rod = drum(.045, .045, foot.distanceTo(focus), ...mid.toArray(), steel, 6);
    rod.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), foot.sub(focus).normalize());
  }
}

function refinery(kit) {
  const { body, block, drum, section, switchgear, steel, dark, shadow, armor, edge, glow, ore, amber, caution } = kit;
  block(7.1, .36, 5.6, 0, .2, 0, dark);
  block(3.55, 1.95, 4.83, -1.43, 1.33, 0, armor);
  block(3.73, .24, 5.05, -1.43, 2.41, 0, edge);
  for (const s of [-1, 1]) {
    const z = s * 1.32;
    drum(1.08, 1.08, 2.89, 2.06, 1.81, z, steel, 16);
    drum(1.11, 1.11, .43, 2.06, 2.27, z, glow, 16);
    for (const y of [.57, 1.69, 3.1]) drum(1.12, 1.12, .12, 2.06, y, z, dark, 16);
    drum(.83, .83, .07, 2.06, 3.29, z, dark, 16);
    section('tank-cap-' + s, () => {
      drum(.39, 1.08, .55, 2.06, 3.53, z, armor, 16);
      drum(.41, .41, .18, 2.06, 3.89, z, edge, 12);
      drum(.25, .25, .17, 2.06, 4.01, z, steel);
    });
    section('valve-' + s, () => {
      drum(.18, .18, 1.14, 3.17, 2.89, z, amber);
      drum(.32, .32, .14, 3.17, 3.46, z, edge);
    }, { protruding: true });
    section('gauge-' + s, () => {
      drum(.16, .16, 1.26, -3.27, 1.68, z, steel);
      drum(.22, .22, .25, -3.27, 2.28, z, amber);
    }, { protruding: true });
    switchgear('pump-' + s, -2.76, 2.58, s * 1.69);
    block(.83, 2.16, 1.38, .56, 1.45, s * 2.02, shadow);
    switchgear('controller-' + s, .56, 2.58, s * 2.02);
    section('feed-' + s, () => {
      drum(.18, .18, 1.42, .62, 2.68, z, amber).rotation.z = Math.PI / 2;
      for (const x of [.2, .88]) drum(.25, .25, .18, x, 2.68, z, steel).rotation.z = Math.PI / 2;
    }, { shape: 'rod' });
    block(3.14, .74, .17, -1.41, 1.52, s * 2.44, dark);
    for (let i = 0; i < 6; i++) block(.31, .49, .18, -2.64 + i * .48, 1.5, s * 2.48, amber);
    section('duct-' + s, () => block(3.42, .22, .27, -1.41, 2, s * 2.51, steel), { shape: 'rod' });
  }
  // Striped process stack, with a ring gallery and external flue.
  drum(.72, .9, .73, -1.24, 2.81, 1.37, dark, 12);
  drum(.55, .72, 2.62, -1.24, 4.13, 1.37, armor, 12);
  for (const y of [3.69, 4.62, 5.31]) drum(.91 - y * .062, .94 - y * .062, .32, -1.24, y, 1.37, glow, 12);
  drum(.47, .47, .06, -1.24, 5.48, 1.37, dark, 12);
  section('gallery', () => drum(.94, .94, .13, -1.24, 3.41, 1.37, steel, 12));
  section('flue', () => {
    drum(.24, .24, 1.86, -.24, 3.43, 1.9, shadow);
    drum(.31, .31, .16, -.24, 4.26, 1.9, amber);
  }, { shape: 'rod' });
  // CollectorCargo pours at (-.7, 3.5, -.7) relative to this local frame.
  block(2.62, .68, 2, -.7, 2.82, -.77, shadow);
  for (const s of [-1, 1]) {
    block(.21, .46, 2.13, -.7 + s * 1.27, 3.3, -.77, steel).rotation.z = -s * .28;
    section('hopper-rim-' + s, () => block(2.77, .39, .17, -.7, 3.32, -.77 + s * 1.03, caution));
  }
  for (let i = 0; i < 12; i++) {
    const chunk = new THREE.Mesh(new THREE.OctahedronGeometry(.44), ore);
    chunk.geometry.userData.hasUV = true;
    chunk.position.set(-1.51 + (i % 4) * .54, 3.31 + .21 * Math.sin(i * 3.4), -1.27 + Math.floor(i / 4) * .51);
    chunk.rotation.set(i, i * .4, i * .75);
    body.add(chunk);
  }
}

// Broad, high-contrast paint survives mipmapping down to the Map view.
export function paintInsignia(ctx, kind, color) {
  ctx.fillStyle = color;
  ctx.fillRect(0, 0, 256, 256);
  ctx.fillStyle = 'rgba(4,17,28,.26)';
  ctx.fillRect(0, 0, 256, 256);
  const chalk = '#fffae5';
  ctx.fillStyle = chalk;
  const disc = (x, y, radius) => {
    ctx.beginPath(); ctx.arc(x, y, radius, 0, Math.PI * 2); ctx.fill();
  };
  if (kind === 'factory') {
    // A gear on the flatbed distinguishes assembly from freight delivery.
    ctx.save();
    ctx.translate(81, 87);
    for (let i = 0; i < 8; i++) {
      ctx.fillRect(-13, -65, 26, 28);
      ctx.rotate(Math.PI / 4);
    }
    disc(0, 0, 51);
    ctx.fillStyle = color; disc(0, 0, 23);
    ctx.restore();
    ctx.fillRect(16, 158, 219, 21);
    ctx.beginPath(); ctx.moveTo(154, 76); ctx.lineTo(208, 76); ctx.lineTo(237, 135);
    ctx.lineTo(237, 164); ctx.lineTo(154, 164); ctx.closePath(); ctx.fill();
    ctx.fillStyle = color;
    ctx.beginPath(); ctx.moveTo(169, 96); ctx.lineTo(200, 96); ctx.lineTo(217, 134);
    ctx.lineTo(169, 134); ctx.closePath(); ctx.fill();
    for (const x of [49, 102, 202]) {
      ctx.fillStyle = color; disc(x, 183, 27);
      ctx.fillStyle = chalk; disc(x, 183, 19);
    }
  } else {
    // Helmet, chin and the shoulders of a uniform with a split collar.
    ctx.beginPath(); ctx.arc(128, 97, 72, Math.PI, 2 * Math.PI); ctx.fill();
    ctx.fillRect(43, 91, 170, 19);
    ctx.beginPath(); ctx.arc(128, 121, 51, 0, Math.PI); ctx.fill();
    ctx.beginPath(); ctx.moveTo(27, 232); ctx.lineTo(36, 193); ctx.lineTo(84, 169);
    ctx.lineTo(128, 208); ctx.lineTo(172, 169); ctx.lineTo(220, 193); ctx.lineTo(229, 232);
    ctx.closePath(); ctx.fill();
  }
  ctx.fillStyle = 'rgba(24,33,41,.25)';
  for (let i = 0; i < 256; i += 64) ctx.fillRect(0, i, 256, 2);
  for (const x of [10, 246]) for (const y of [10, 246]) disc(x, y, 4);
}

export function paintExit(ctx, factory) {
  ctx.fillStyle = factory ? '#514f47' : '#79786e'; ctx.fillRect(0, 0, 256, 256);
  for (const s of [-1, 1]) {
    const x = 128 + s * 78;
    if (factory) {
      ctx.fillStyle = '#363735'; ctx.fillRect(x - 19, 0, 38, 256);
      ctx.fillStyle = '#494945';
      for (let y = 0; y < 256; y += 14) ctx.fillRect(x - 19, y, 38, 6);
    } else {
      ctx.fillStyle = '#42453d';
      for (let i = 0; i < 4; i++) {
        const y = 16 + i * 57 + s * 11;
        ctx.fillRect(x - 12, y, 24, 21); ctx.fillRect(x - 10, y + 24, 20, 10);
      }
    }
    ctx.fillStyle = factory ? '#e5b54b' : '#e1decb';
    ctx.fillRect(128 + s * 113 - 5, 0, 10, 256);
  }
  ctx.lineWidth = factory ? 16 : 21;
  ctx.strokeStyle = factory ? '#ffc847' : '#fff3ce';
  for (const y of [27, 100, 173]) {
    ctx.beginPath(); ctx.moveTo(85, y + 32); ctx.lineTo(128, y); ctx.lineTo(171, y + 32); ctx.stroke();
  }
}

export function addExit(model, building, paint) {
  const factory = building.kind === 'factory', direction = building.team === 'player' ? 1 : -1;
  const width = factory ? 4.12 : 1.86, depth = factory ? 4.12 : 4.42;
  const lane = new THREE.Mesh(new THREE.PlaneGeometry(width, depth), paint.clone());
  lane.rotation.x = -Math.PI / 2;
  if (direction === -1) lane.rotation.z = Math.PI;
  lane.position.set(0, .085, direction * (depth / 2 - 7.05));
  lane.receiveShadow = true;
  lane.userData.decoration = true;
  const lights = new THREE.InstancedMesh(new THREE.BoxGeometry(.21, .08, .45),
    new THREE.MeshBasicMaterial({ color: 0xfff3bb, toneMapped: false }), 6);
  // The near roof hides the first stretch of pavement from the map camera.
  const first = direction === 1 ? 5.3 : 4.17;
  const matrix = new THREE.Matrix4();
  for (let i = 0; i < 6; i++) {
    const distance = THREE.MathUtils.lerp(first, 6.65, Math.floor(i / 2) / 2);
    lights.setMatrixAt(i, matrix.makeTranslation((i % 2 ? 1 : -1) * width * .44, .14,
      -direction * distance));
  }
  lights.userData.decoration = true;
  lights.visible = false;
  model.add(lane, lights);
  model.userData.exit = { lane, lights, dispatched: -Infinity };
}

// A normal dispatch can already be on the rally grid in its first snapshot.
// Cue its origin without moving the unit away from its selectable position.
export function dispatchSource(unit, previousGarrison, buildings) {
  if (previousGarrison != null) return buildings.find(b => b.id === previousGarrison);
  // A new Refinery's bonus Collector appears beside it, behind the Factory.
  if (unit.kind === 'collector' && buildings.some(b => b.team === unit.team && b.kind === 'refinery'
    && Math.abs(unit.z - b.z) < 3)) return;
  const kind = unit.kind === 'soldier' || unit.kind === 'rocket' ? 'barracks' : 'factory';
  return buildings.find(b => b.kind === kind && b.team === unit.team && b.hp > 0 && !b.construction_remaining);
}

export function updateExit(exit, ready, time, reduced) {
  const age = time - exit.dispatched;
  exit.lane.visible = ready;
  exit.lights.visible = ready && age < 1.35;
  if (exit.lights.visible) exit.lights.count = reduced ? 6 : 2 + 2 * Math.floor((age % .675) / .225);
}
