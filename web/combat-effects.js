import * as THREE from './three.module.js';
import { Projectile, Tracers } from './projectiles.js';
import { TerrainDamage, surfaceY, paved } from './terrain-damage.js';

// All flames, smoke and sparks share two instanced draws. Fixed budgets keep a
// simultaneous army wipe from creating an unbounded number of GPU resources.
const random = (min, max) => min + Math.random() * (max - min);
const clamp = value => Math.max(0, Math.min(1, value));

function particleTexture(smoke) {
  const size = 128, half = size / 2;
  const canvas = document.createElement('canvas'); canvas.width = canvas.height = size;
  const ctx = canvas.getContext('2d');
  let seed = smoke ? 109 : 211;
  const next = () => { seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0; return seed / 4294967296; };
  const puff = (x, y, r, peak, mid) => {
    const g = ctx.createRadialGradient(x, y, 0, x, y, r);
    g.addColorStop(0, `rgba(255,255,255,${peak})`);
    g.addColorStop(.5, `rgba(255,255,255,${mid})`);
    g.addColorStop(1, 'rgba(255,255,255,0)');
    ctx.fillStyle = g;
    ctx.fillRect(x - r, y - r, r * 2, r * 2);
  };
  if (smoke) {
    puff(half, half, half * .82, .62, .34);
    for (let i = 0; i < 16; i++) {
      const a = (i / 16) * Math.PI * 2 + next() * .4, d = (.1 + next() * .26) * size;
      puff(half + Math.cos(a) * d, half + Math.sin(a) * d, (.18 + next() * .16) * size, .34 + next() * .18, .12);
    }
  } else {
    puff(half, half, half * .96, 1, .35);
    for (let i = 0; i < 8; i++) {
      const a = (i / 8) * Math.PI * 2 + next() * .5, d = (.08 + next() * .16) * size;
      puff(half + Math.cos(a) * d, half + Math.sin(a) * d, (.16 + next() * .12) * size, .55, .15);
    }
  }
  return new THREE.CanvasTexture(canvas);
}

function debrisGrainTextures() {
  let seed = 313;
  const next = () => { seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0; return seed / 4294967296; };
  const make = (paint, colorSpace) => {
    const canvas = document.createElement('canvas'); canvas.width = canvas.height = 128;
    paint(canvas.getContext('2d'), 128);
    const texture = new THREE.CanvasTexture(canvas);
    texture.colorSpace = colorSpace;
    texture.wrapS = texture.wrapT = THREE.RepeatWrapping;
    return texture;
  };
  return {
    map: make((ctx, s) => {
      ctx.fillStyle = '#e8eae8'; ctx.fillRect(0, 0, s, s);
      ctx.strokeStyle = 'rgba(54,56,54,.6)'; ctx.lineWidth = 2;
      for (const p of [32, 96]) {
        ctx.beginPath(); ctx.moveTo(p, 0); ctx.lineTo(p, s); ctx.stroke();
        ctx.beginPath(); ctx.moveTo(0, p); ctx.lineTo(s, p); ctx.stroke();
      }
      for (let i = 0; i < 1100; i++) {
        ctx.fillStyle = next() < .5 ? 'rgba(255,255,255,.2)' : 'rgba(52,54,50,.28)';
        ctx.fillRect(next() * s, next() * s, 1 + next() * 2.5, 1 + next() * 2);
      }
    }, THREE.SRGBColorSpace),
    bumpMap: make((ctx, s) => {
      ctx.fillStyle = '#848484'; ctx.fillRect(0, 0, s, s);
      ctx.strokeStyle = '#242424'; ctx.lineWidth = 2.5;
      for (const p of [32, 96]) {
        ctx.beginPath(); ctx.moveTo(p, 0); ctx.lineTo(p, s); ctx.stroke();
        ctx.beginPath(); ctx.moveTo(0, p); ctx.lineTo(s, p); ctx.stroke();
      }
      for (let i = 0; i < 1300; i++) {
        ctx.fillStyle = next() < .5 ? 'rgba(215,215,215,.32)' : 'rgba(40,40,40,.32)';
        ctx.fillRect(next() * s, next() * s, 1 + next() * 2.5, 1 + next() * 2);
      }
    }, THREE.NoColorSpace),
  };
}

function particleBatch(scene, capacity, smoke) {
  const texture = particleTexture(smoke);
  const geometry = new THREE.PlaneGeometry(1, 1);
  const alpha = new THREE.InstancedBufferAttribute(new Float32Array(capacity), 1);
  geometry.setAttribute('particleAlpha', alpha);
  const material = new THREE.ShaderMaterial({
    uniforms: { map: { value: texture }, ...THREE.UniformsUtils.clone(THREE.UniformsLib.fog) },
    vertexShader: `
      attribute float particleAlpha;
      varying vec2 vUv;
      varying vec4 vTint;
      #include <fog_pars_vertex>
      void main() {
        vUv = uv;
        vTint = vec4(instanceColor, particleAlpha);
        vec4 mvPosition = modelViewMatrix * instanceMatrix * vec4(position, 1.0);
        gl_Position = projectionMatrix * mvPosition;
        #include <fog_vertex>
      }`,
    fragmentShader: `
      uniform sampler2D map;
      varying vec2 vUv;
      varying vec4 vTint;
      #include <fog_pars_fragment>
      void main() {
        gl_FragColor = texture2D(map, vUv) * vTint;
        #include <colorspace_fragment>
        #include <fog_fragment>
      }`,
    transparent: true, depthWrite: false, fog: true,
    blending: smoke ? THREE.NormalBlending : THREE.AdditiveBlending,
  });
  const mesh = new THREE.InstancedMesh(geometry, material, capacity);
  mesh.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
  mesh.setColorAt(0, new THREE.Color());
  mesh.instanceColor.setUsage(THREE.DynamicDrawUsage);
  mesh.frustumCulled = false; mesh.count = 0;
  mesh.renderOrder = smoke ? 1 : 2;
  scene.add(mesh);
  return { mesh, alpha, texture, capacity, particles: [] };
}

const CHAR_DEBRIS = new THREE.Color(0x2c302e);
const ARC_UP = new THREE.Vector3(0, 1, 0);
const ARC_FALLBACK = new THREE.Vector3(1, 0, 0);
const arcTan = new THREE.Vector3(), arcP1 = new THREE.Vector3(), arcP2 = new THREE.Vector3();

function makeFallenPool(geometry, material, capacity, scene) {
  const mesh = new THREE.InstancedMesh(geometry, material, capacity);
  mesh.setColorAt(0, new THREE.Color());
  mesh.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
  mesh.castShadow = true;
  mesh.receiveShadow = true;
  mesh.frustumCulled = false;
  mesh.count = 0;
  scene.add(mesh);
  return { mesh, cursor: 0, capacity };
}

function buildRibbonGeometry(segments, halfWidth) {
  const positions = [];
  for (const [p0, p1] of segments) {
    arcTan.subVectors(p1, p0);
    if (arcTan.lengthSq() < 1e-6) continue;
    arcTan.normalize();
    arcP1.crossVectors(arcTan, ARC_UP);
    if (arcP1.lengthSq() < 1e-4) arcP1.crossVectors(arcTan, ARC_FALLBACK);
    arcP1.normalize().multiplyScalar(halfWidth);
    arcP2.crossVectors(arcTan, arcP1).normalize().multiplyScalar(halfWidth);
    for (const perp of [arcP1, arcP2]) {
      const a = p0.clone().add(perp), b = p0.clone().sub(perp);
      const c = p1.clone().add(perp), d = p1.clone().sub(perp);
      positions.push(a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z);
      positions.push(b.x, b.y, b.z, d.x, d.y, d.z, c.x, c.y, c.z);
    }
  }
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(positions, 3));
  return geometry;
}

export class CombatEffects {
  // `sound(name, x, z, options)` plays a sound at a place on the field.
  constructor(scene, compact, foliage, sound = () => {}) {
    this.scene = scene;
    this.sound = sound;
    this.compact = compact;
    this.shotLimit = compact ? 80 : 128;
    this.tracers = new Tracers(scene, this.shotLimit);
    this.ground = new TerrainDamage(scene, compact, foliage);
    this.smoke = particleBatch(scene, compact ? 220 : 440, true);
    this.glow = particleBatch(scene, compact ? 280 : 560, false);
    this.transform = new THREE.Object3D();
    this.color = new THREE.Color();
    this.coolFlame = new THREE.Color(0xe23808);
    this.projectiles = [];
    this.remains = [];
    this.shockwaves = [];
    this.arcs = [];
    const grain = debrisGrainTextures();
    this.fallenMap = grain.map;
    this.fallenBump = grain.bumpMap;
    this.fallenMaterial = new THREE.MeshStandardMaterial({
      color: 0xffffff, roughness: .82, metalness: .3,
      map: this.fallenMap, bumpMap: this.fallenBump, bumpScale: .055,
    });
    const plateCap = compact ? 64 : 128, smallCap = compact ? 32 : 64;
    this.fallenBatches = {
      plate: makeFallenPool(new THREE.BoxGeometry(1, 1, 1), this.fallenMaterial, plateCap, this.scene),
      wheel: makeFallenPool(new THREE.CylinderGeometry(.5, .5, 1, 10), this.fallenMaterial, smallCap, this.scene),
      helmet: makeFallenPool(new THREE.SphereGeometry(.5, 8, 5, 0, Math.PI * 2, 0, Math.PI * .65), this.fallenMaterial, smallCap, this.scene),
      rod: makeFallenPool(new THREE.CylinderGeometry(.42, .5, 1, 6).rotateX(Math.PI / 2), this.fallenMaterial, smallCap, this.scene),
    };
    this.sectionLimit = compact ? 12 : 24;
    this.sections = [];
    this.sectionMaterial = new THREE.MeshStandardMaterial({ vertexColors: true, map: this.fallenMap, roughness: .87, metalness: .26 });
    this.fallenParts = this.fallenBatches.plate.mesh;
    this.fallenPieces = [];
    this.time = 0;
    this.shake = 0;
    this.demolitionShake = 0;
    this.reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');
  }
  // Unique multi-material assemblies share the ordinary debris physics, but
  // keep their silhouette through flight and landing. Bound even settled draws.
  dropSection({ geometry, origin, outX, outZ }) {
    if (this.sections.length >= this.sectionLimit) {
      const oldest = this.sections.shift();
      this.fallenPieces = this.fallenPieces.filter(p => p !== oldest);
      this.removeSection(oldest);
    }
    geometry.computeBoundingBox();
    const size = geometry.boundingBox.getSize(new THREE.Vector3());
    const pivot = geometry.boundingBox.getCenter(new THREE.Vector3()).add(origin);
    geometry.center();
    const mesh = new THREE.Mesh(geometry, this.sectionMaterial);
    mesh.castShadow = mesh.receiveShadow = true;
    mesh.position.copy(pivot);
    this.scene.add(mesh);
    const speed = random(3.6, 5.2);
    const piece = { mesh, shape: 'section', x: pivot.x, y: pivot.y, z: pivot.z,
      vx: outX * speed, vy: random(2, 4), vz: outZ * speed,
      ax: 0, ay: 0, az: 0, spin: random(-5, 5), bounces: 2, moving: true,
      sx: Math.max(size.x, size.z), sy: Math.min(size.x, size.y, size.z), size };
    this.sections.push(piece);
    if (this.reducedMotion.matches) {
      piece.x += outX * 3;
      piece.z += outZ * 3;
      this.settleSection(piece);
    } else this.fallenPieces.push(piece);
    return piece;
  }
  settleSection(p) {
    // Rest the broadest face on the terrain, even for vertical wall panels.
    p.moving = false;
    p.y = surfaceY(p.x, p.z) + p.sy * .5;
    p.ax = p.size.z === p.sy ? Math.PI / 2 : 0;
    p.az = !p.ax && p.size.x === p.sy ? Math.PI / 2 : 0;
    p.mesh.position.set(p.x, p.y, p.z);
    p.mesh.rotation.set(p.ax, p.ay, p.az, 'YXZ');
  }
  removeSection(piece) {
    this.scene.remove(piece.mesh);
    piece.mesh.geometry.dispose();
  }
  dropPart(part) {
    if (part.geometry) return this.dropSection(part);
    const origin = part.origin;
    const shape = this.fallenBatches[part.shape] ? part.shape : 'plate';
    const pool = this.fallenBatches[shape];
    const slot = pool.cursor++ % pool.capacity;
    pool.mesh.count = Math.min(pool.capacity, Math.max(pool.mesh.count, slot + 1));
    const raw = [
      Math.max(.08, part.size?.x || .2),
      Math.max(.08, part.size?.y || .15),
      Math.max(.08, part.size?.z || .2),
    ].sort((a, b) => a - b);
    let sx, sy, sz;
    if (shape === 'wheel') {
      const dia = Math.min(1.05, Math.max(.42, raw[2]));
      sy = Math.min(.36, Math.max(.18, raw[0]));
      sx = sz = dia;
    } else if (shape === 'helmet') {
      const dia = Math.min(.58, Math.max(.38, raw[2]));
      sy = Math.min(.26, Math.max(.16, raw[0]));
      sx = sz = dia;
    } else if (shape === 'rod') {
      const thick = Math.min(.22, Math.max(.07, raw[1]));
      sx = sy = thick;
      sz = Math.min(1.35, Math.max(.22, raw[2]));
    } else {
      sy = Math.min(.28, raw[0]);
      sx = Math.min(1.25, raw[1]);
      sz = Math.min(1.45, raw[2]);
    }
    const outX = part.outX ?? random(-1, 1), outZ = part.outZ ?? random(-1, 1);
    const speed = random(2.2, 4.2);
    const piece = {
      shape,
      mesh: pool.mesh,
      slot,
      x: origin.x,
      y: Math.max(.2, origin.y),
      z: origin.z,
      vx: part.vx ?? (outX * speed + random(-.8, .8)),
      vy: part.vy ?? random(3.2, 5.6),
      vz: part.vz ?? (outZ * speed + random(-.8, .8)),
      ax: random(0, 6.28),
      ay: random(0, 6.28),
      az: random(0, 6.28),
      sx, sy, sz,
      spin: random(-9, 9),
      bounces: 2,
      moving: true,
    };
    this.fallenPieces = this.fallenPieces.filter(p => !(p.shape === shape && p.slot === slot));
    if (this.reducedMotion.matches) {
      piece.x += outX * 1.5;
      piece.z += outZ * 1.5;
      piece.y = surfaceY(piece.x, piece.z) + sy * .5;
      piece.ax = piece.az = 0;
      piece.moving = false;
    } else this.fallenPieces.push(piece);
    this.color.setHex(part.color ?? 0x5c625e).lerp(CHAR_DEBRIS, random(.45, .65)).multiplyScalar(random(.75, .92));
    pool.mesh.setColorAt(slot, this.color);
    pool.mesh.instanceColor.needsUpdate = true;
    this.transform.position.set(piece.x, piece.y, piece.z);
    this.transform.rotation.set(piece.ax, piece.ay, piece.az);
    this.transform.scale.set(piece.sx, piece.sy, piece.sz);
    this.transform.updateMatrix();
    pool.mesh.setMatrixAt(slot, this.transform.matrix);
    pool.mesh.instanceMatrix.needsUpdate = true;
    if (!piece.moving) return piece;
    for (let i = 0; i < 3; i++) {
      this.emit('spark', origin, {
        size: random(.08, .14),
        life: random(.18, .38),
        vx: piece.vx * .5 + random(-1.4, 1.4),
        vy: random(1, 3.2),
        vz: piece.vz * .5 + random(-1.4, 1.4),
        gravity: 14,
        color: 0xffd27a,
      });
    }
    return piece;
  }
  electricSpark(position, scale = 1, contact = null) {
    if (this.reducedMotion.matches) return;
    this.emit('flash', position, { size: .48 * scale, life: .055, vy: 0, color: 0x38d8ff });
    this.emit('flash', position, { size: .22 * scale, life: .04, vy: 0, color: 0xebfcff });
    const count = (contact ? 4 : 10) + Math.floor(Math.random() * 5);
    const colors = [0x00d8ff, 0x4ae8ff, 0xffb820, 0xff7810];
    for (let i = 0; i < count; i++) {
      const angle = random(0, Math.PI * 2), speed = random(2.4, 6.4) * scale;
      this.emit('electric', position, {
        size: random(.15, .24) * scale,
        stretch: random(3.8, 5.4),
        life: random(.42, .80),
        vx: Math.cos(angle) * speed,
        vz: Math.sin(angle) * speed,
        vy: random(-.4, 3.0) * scale,
        gravity: 22,
        bounces: 2,
        angle,
        color: colors[i % (contact ? 2 : colors.length)],
      });
    }
    const bolts = contact ? 1 : 2 + (Math.random() < .5 ? 1 : 0);
    for (let b = 0; b < bolts; b++) {
      if (this.arcs.length >= 24) this.removeArc(this.arcs.shift());
      const span = (.65 + Math.random() * .75) * scale;
      const theta = random(0, Math.PI * 2), dy = random(-.25, .65) * scale;
      const start = new THREE.Vector3(position.x, position.y, position.z);
      const end = contact || new THREE.Vector3(
        position.x + Math.cos(theta) * span,
        Math.max(.08, position.y + dy),
        position.z + Math.sin(theta) * span,
      );
      const points = [];
      for (let i = 0; i <= 6; i++) {
        const f = i / 6, jitter = i === 0 || i === 6 ? 0 : .20 * scale;
        // A short jumps up over the cover plate, then grounds on the other post.
        const lift = contact ? Math.sin(Math.PI * f) * .77 : 0;
        points.push(new THREE.Vector3(
          THREE.MathUtils.lerp(start.x, end.x, f) + lift * .55 + random(-jitter, jitter),
          Math.max(.05, THREE.MathUtils.lerp(start.y, end.y, f) + lift + random(-jitter, jitter)),
          THREE.MathUtils.lerp(start.z, end.z, f) + random(-jitter, jitter),
        ));
      }
      const segments = [];
      for (let i = 0; i < points.length - 1; i++) segments.push([points[i], points[i + 1]]);
      // Add a short forked branch off the mid-bolt.
      const forkBase = points[2 + Math.floor(Math.random() * 2)];
      const forkMid = forkBase.clone().add(new THREE.Vector3(random(-.28, .28) * scale, random(-.12, .24) * scale, random(-.28, .28) * scale));
      const forkTip = forkMid.clone().add(new THREE.Vector3(random(-.24, .24) * scale, random(-.14, .18) * scale, random(-.24, .24) * scale));
      segments.push([forkBase, forkMid], [forkMid, forkTip]);

      const group = new THREE.Group();
      const haloMat = new THREE.MeshBasicMaterial({
        color: 0x24d4ff, transparent: true, opacity: .82,
        blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.DoubleSide, toneMapped: false,
      });
      const coreMat = new THREE.MeshBasicMaterial({
        color: 0xe8fcff, transparent: true, opacity: .95,
        blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.DoubleSide, toneMapped: false,
      });
      const halo = new THREE.Mesh(buildRibbonGeometry(segments, .085 * scale), haloMat);
      const core = new THREE.Mesh(buildRibbonGeometry(segments, .028 * scale), coreMat);
      group.renderOrder = 3;
      group.add(halo, core);
      this.scene.add(group);
      this.arcs.push({ group, haloMat, coreMat, age: 0, fresh: !!contact, life: contact ? .23 : random(.14, .22) });
    }
  }
  removeArc(arc) {
    this.scene.remove(arc.group);
    arc.group.traverse(object => object.geometry?.dispose());
    arc.haloMat.dispose();
    arc.coreMat.dispose();
  }
  emit(type, position, options = {}) {
    const batch = type === 'smoke' || type === 'dust' ? this.smoke : this.glow;
    if (batch.particles.length >= batch.capacity) {
      // Keep release and contact legible even amid a burning base.
      if (!options.priority) return;
      const slot = batch.particles.findIndex(p => !p.priority);
      batch.particles.splice(Math.max(0, slot), 1);
    }
    batch.particles.push({ type, x: position.x, y: position.y, z: position.z,
      vx: random(-.5, .5), vy: 1, vz: random(-.5, .5), age: 0,
      life: 1, size: 1, stretch: 1, color: 0xff8b24, ...options });
  }
  smokePuff(position, size = 1) {
    this.emit('smoke', position, { size, life: random(1.6, 2.6), vy: random(1.2, 2.5),
      vx: random(.2, .7), color: 0x454641 });
  }
  burn(position, scale = 1) {
    const origin = { x: position.x + random(-.45, .45) * scale,
      y: position.y, z: position.z + random(-.45, .45) * scale };
    this.emit('flame', origin, { size: random(1.1, 1.6) * scale, stretch: 1.8,
      vy: random(2, 3.8) * scale, life: random(.55, .85), color: 0xffa522 });
    this.emit('flash', origin, { size: .8 * scale, stretch: 1.4, vy: .6,
      life: .2, color: 0xffe7a0 });
    this.emit('spark', origin, { size: .1 * scale, life: random(.7, 1.3),
      vy: random(2.5, 4.5), vx: random(-1, 1), color: 0xffcc69 });
    this.smokePuff({ ...origin, y: origin.y + .6 * scale }, 1.2 * scale);
  }
  burst(position, scale, explosive = true) {
    if (explosive) {
      this.emit('flash', position, { size: scale * 4, life: .16, vy: 0, color: 0xffe6ac, fresh: true, priority: true });
      for (let i = 0; i < 10; i++) {
        this.emit('flame', position, { size: random(.7, 1.5) * scale, life: random(.35, .65),
          vx: random(-3, 3) * scale, vy: random(1, 4) * scale, vz: random(-3, 3) * scale });
      }
      this.shake = Math.max(this.shake, Math.min(.32, scale * .12));
    }
    for (let i = 0; i < (explosive ? 18 : 6); i++) {
      const angle = random(0, Math.PI * 2), speed = random(1, 5) * scale;
      this.emit('spark', position, { size: random(.06, .13) * scale, life: random(.3, .85),
        vx: Math.cos(angle) * speed, vz: Math.sin(angle) * speed,
        vy: random(1, 6) * scale, gravity: 10, color: 0xffdf93 });
    }
    const dustCount = explosive ? 7 : 3;
    for (let i = 0; i < dustCount; i++) {
      const angle = i / dustCount * Math.PI * 2;
      this.emit('dust', { ...position, y: .2 }, {
        size: scale * (explosive ? 1.2 : .72),
        life: random(explosive ? .7 : .45, explosive ? 1.3 : .8),
        vx: Math.cos(angle) * scale * (explosive ? 2.5 : 1.8),
        vz: Math.sin(angle) * scale * (explosive ? 2.5 : 1.8),
        vy: explosive ? .2 : .45,
        color: 0x9f9675,
      });
      if (explosive) this.smokePuff(position, scale * random(1, 2));
    }
  }
  // The colored light on the ground uses the same additive draw as the
  // flash. No extra light sources or shader changes as volleys come and go.
  flash(point, size, life, color, spill) {
    const reduced = this.reducedMotion.matches;
    const fixed = { vx: 0, vy: 0, vz: 0, fresh: true };
    this.emit('flash', point, { ...fixed, size: size * (reduced ? .72 : 1), life,
      color: 0xffefc2, priority: true, opacity: reduced ? .55 : 1 });
    if (reduced) return;
    this.emit('halo', point, { ...fixed, size: size * 1.65, life: life * 1.4, color, opacity: .46 });
    if (spill) {
      const { x, z } = point;
      this.emit('spill', { x, y: surfaceY(x, z) + .05, z }, {
        ...fixed, size: size * 2.8, life: life * 1.5, color, opacity: .38 });
    }
  }

  fire(shot, muzzle = null, victim = null, delay = 0) {
    // At saturation leave existing flights intact. An omitted shot can't
    // hold up the victim's damage or outlive the fixed tracer buffer.
    if (this.projectiles.length >= this.shotLimit) return this.time;
    const p = new Projectile(shot, muzzle, victim, this.time + delay);
    this.projectiles.push(p);
    const { start, direction, profile } = p;
    const size = profile.flash, heavy = !!profile.scar;
    this.sound(p.sound, start.x, start.z);
    this.flash(start, size, heavy ? .09 : .055, profile.color, heavy);
    if (!this.reducedMotion.matches) {
      const jet = start.clone().addScaledVector(direction, size * .36);
      this.emit('jet', jet, { size: size * .56, stretch: 2.5, life: heavy ? .07 : .045,
        vx: 0, vy: 0, vz: 0, axis: direction, color: profile.color, fresh: true });
      if (heavy && !p.rocket) {
        // A low fan lifts dust on either side of the flash.
        for (const sign of [-1, 1]) {
          const side = sign * random(2.5, 4);
          const { x, z } = start;
          this.emit('dust', { x, y: surfaceY(x, z) + .18, z }, {
            size, life: random(.4, .65), opacity: .68, color: paved(x, z) ? 0xaaa79e : 0xb7a078,
            vx: direction.x - direction.z * side, vz: direction.z + direction.x * side,
            vy: .42, fresh: true });
        }
      }
      // Gas rolls out and up. A rocket leaves a wider cloud behind the pose.
      for (let i = 0; i < (heavy ? 4 : 1); i++) {
        const speed = p.rocket ? random(-3, -.5) : random(1.2, 3.8);
        const side = random(-1, 1) * size;
        this.emit('smoke', start, { size: size * random(.48, .82), life: heavy ? random(.48, .94) : .32,
          vx: direction.x * speed - direction.z * side, vz: direction.z * speed + direction.x * side,
          vy: random(.4, 1.1), color: i % 2 ? 0x978e7e : 0xd5ccba, fresh: true });
      }
    }
    return p.arrival;
  }

  impact({ end, normal, direction, profile, surface, scar, fromUnit }) {
    const { weight, color } = profile;
    const heavy = !!profile.scar, metal = surface === 'metal', soft = surface === 'soft';
    this.sound(heavy ? 'impact' : 'strike', end.x, end.z, { size: weight, surface });
    this.flash(end, (heavy ? 2.6 : 3.2) * weight, heavy ? .12 : .055, color, heavy);
    if (scar) this.ground.scorch(scar.x, scar.z, profile.scar, fromUnit ? .4 : .52,
      { dx: direction.x, dz: direction.z, heat: .85, passive: this.reducedMotion.matches });
    if (this.reducedMotion.matches) return;
    if (heavy) this.shake = Math.max(this.shake, .065 * weight);

    // Scatter back from the struck face. Metal throws long cooling sparks,
    // masonry a pale gritty plume, cloth just a few short flecks.
    const count = (metal ? 13 : soft ? 3 : 7) * weight;
    for (let i = 0; i < count; i++) {
      const outward = random(2, 7) * Math.sqrt(weight), side = random(-4, 4);
      this.emit(metal ? 'spark' : 'dust', end, {
        vx: normal.x * outward - normal.z * side, vz: normal.z * outward + normal.x * side,
        vy: random(.5, 5) + Math.max(0, normal.y) * outward,
        gravity: 16, bounces: metal ? 1 : 0, fresh: true,
        size: random(.10, .22), stretch: metal ? random(2.2, 4.5) : 1,
        life: random(.26, .62), color: metal ? 0xffda73 : soft ? 0x857960 : 0xcac1ab,
      });
    }
    for (let i = 0; i < (heavy ? 5 : 1); i++) {
      const vx = normal.x * 2 + random(-1.6, 1.6), vz = normal.z * 2 + random(-1.6, 1.6);
      if (heavy) this.emit('flame', end, { size: random(.85, 1.65) * weight, life: random(.2, .4),
        vx, vz, vy: random(.8, 3), color: 0xffae38, fresh: true });
      this.emit('smoke', end, { size: (heavy ? weight : .62) * random(1, 1.7), vx, vz,
        vy: random(.6, 2.4), life: heavy ? random(.7, 1.4) : .42,
        color: surface === 'masonry' ? 0xbeb39f : heavy ? 0x514f48 : 0x948c7b, fresh: true });
    }
    if (heavy) {
      const { x, z } = end;
      const dust = paved(x, z) ? 0x989690 : 0xb8a17c;
      for (let i = 0; i < 6; i++) {
        const angle = i * Math.PI / 3 + random(-.24, .24);
        this.emit('dust', { x, y: surfaceY(x, z) + .18, z }, { size: 1.3 * weight,
          life: random(.48, .85), vx: Math.cos(angle) * 3 * weight, vz: Math.sin(angle) * 3 * weight,
          vy: .42, color: dust, fresh: true });
      }
    }
  }
  explode(blast) {
    const origin = { x: blast.x, y: 1.2, z: blast.z };
    this.burst(origin, 3.8);
    this.sound('demolition', blast.x, blast.z);
    this.demolitionShake = 1;
    // A fast ground-level pressure front, rising fireball and hot flying debris.
    for (let i = 0; i < 24; i++) {
      const angle = i / 24 * Math.PI * 2, speed = random(7, 12);
      this.emit('dust', { ...origin, y: .25 }, { size: random(1.6, 2.8),
        life: random(.8, 1.3), vx: Math.cos(angle) * speed,
        vz: Math.sin(angle) * speed, vy: .35, color: 0xaaa080 });
    }
    for (let i = 0; i < 18; i++) {
      this.emit('flame', origin, { size: random(2, 4), stretch: 1.6,
        life: random(.5, 1), vx: random(-7, 7), vz: random(-7, 7),
        vy: random(4, 12), color: 0xffb431 });
      this.emit('spark', origin, { size: random(.15, .3), life: random(.7, 1.5),
        vx: random(-15, 15), vz: random(-15, 15), vy: random(6, 16),
        gravity: 16, color: 0xffe7a0 });
    }
    for (let i = 0; i < 8; i++) this.smokePuff({ ...origin, y: 2 + i * .6 }, random(3, 5));
    this.ground.crater(blast.x, blast.z, 2.4, { heat: 1 });
    this.ground.scorch(blast.x, blast.z, blast.radius * .95, .65, { heat: 1 });
    this.ground.blast(blast.x, blast.z, blast.radius + 4.5, 1);
    const mesh = new THREE.Mesh(new THREE.RingGeometry(.85, 1, 48),
      new THREE.MeshBasicMaterial({ color: 0xffbc50, transparent: true, opacity: .8,
        side: THREE.DoubleSide, depthWrite: false }));
    mesh.rotation.x = -Math.PI / 2; mesh.position.set(blast.x, .12, blast.z);
    this.scene.add(mesh);
    if (this.shockwaves.length >= 16) this.removeShockwave(this.shockwaves.shift());
    this.shockwaves.push({ mesh, radius: blast.radius, age: 0 });
  }
  removeShockwave(wave) {
    this.scene.remove(wave.mesh); wave.mesh.geometry.dispose(); wave.mesh.material.dispose();
  }
  destroy(entity) {
    entity.destroyed = true;
    const vehicle = ['tank', 'collector', 'demolition'].includes(entity.kind);
    const heavy = vehicle || !entity.isUnit;
    const scale = !entity.isUnit ? 2.5 : vehicle ? 1.25 : .45;
    const position = entity.group.position.clone(); position.y = heavy ? 1.3 : .5;
    if (entity.kind !== 'demolition') {
      this.burst(position, scale, heavy);
      this.sound(!entity.isUnit ? 'collapse' : vehicle ? 'wreck' : 'fall', position.x, position.z,
        { size: entity.kind === 'emplacement' || entity.kind === 'ore_depot' ? .6 : 1 });
      if (entity.kind === 'ore_depot' && entity.storedOre > 1) {
        const chunks = Math.min(18, Math.max(6, Math.ceil(entity.storedOre / 14)));
        for (let i = 0; i < chunks; i++) {
          this.emit('spark', { x: position.x + random(-.6, .6), y: 1.4, z: position.z + random(-.6, .6) }, {
            size: random(.2, .36),
            life: random(.55, 1.0),
            vx: random(-4.5, 4.5),
            vy: random(3.5, 7.2),
            vz: random(-4.5, 4.5),
            gravity: 15,
            bounces: 2,
            color: i % 2 === 0 ? 0xffdc77 : 0xe5b64a,
          });
        }
        for (let i = 0; i < 2; i++) {
          this.emit('dust', { x: position.x + random(-.4, .4), y: .6, z: position.z + random(-.4, .4) }, {
            size: 1.3,
            life: .7,
            vx: random(-1.2, 1.2),
            vy: .6,
            vz: random(-1.2, 1.2),
            color: 0xd8a840,
          });
        }
      }
    }
    // Keep the actual silhouette as a scorched wreck. The model is detached
    // before its selection and health UI are disposed by the renderer.
    const model = entity.group.children[0];
    if (entity.damage.isFacility) {
      entity.damage.collapse(entity.hitFrom);
      for (const part of entity.damage.takeDetached()) this.dropPart(part);
    }
    entity.group.remove(model);
    const wreck = new THREE.Group(); wreck.position.copy(entity.group.position); wreck.add(model);
    for (const child of [...model.children]) {
      if (child.userData.decoration) {
        model.remove(child);
        if (child.isInstancedMesh) child.dispose();
        child.geometry.dispose(); child.material.dispose();
      }
    }
    const material = new THREE.MeshStandardMaterial({ color: heavy ? 0x33332c : 0x55543d,
      roughness: 1, transparent: true });
    const shell = entity.damage.isFacility ? new THREE.MeshStandardMaterial({
      color: 0xc3bdb2, vertexColors: true, map: this.fallenMap,
      flatShading: true, roughness: .94, transparent: true,
    }) : null;
    const folding = [];
    model.traverse(object => {
      if (!object.isMesh) return;
      if (shell && object.morphTargetInfluences) {
        object.material = shell;
        folding.push(object);
      } else object.material = material;
      object.castShadow = false;
    });
    this.scene.add(wreck);
    // The ground keeps the scar after the wreck is gone. A truck's own blast
    // leaves a larger one.
    if (entity.kind !== 'demolition') {
      this.ground.scorch(position.x, position.z, heavy ? scale * 2.2 : 1, heavy ? .6 : .4);
      if (vehicle) this.ground.crater(position.x, position.z, .95);
      else if (heavy) this.ground.crater(position.x, position.z, 1.35);
      this.ground.blast(position.x, position.z, !entity.isUnit ? 7.5 : 4.2, !entity.isUnit ? .75 : .45);
    }
    const debris = new THREE.InstancedMesh(new THREE.BoxGeometry(1, 1, 1), material, heavy ? 12 : 3);
    debris.frustumCulled = false; this.scene.add(debris);
    const pieces = Array.from({ length: debris.count }, () => ({
      vx: random(-3, 3) * scale, vz: random(-3, 3) * scale, vy: random(3, 7) * scale,
      size: random(.12, .35) * scale, spin: random(-5, 5), angle: random(0, 6.28),
    }));
    if (this.remains.length >= 32) this.removeRemains(this.remains.shift());
    this.remains.push({ wreck, model, material, shell, folding, debris, pieces, age: 0, emission: 0,
      duration: heavy ? 10 : 3, heavy, vehicle, scale, position,
      height: model.scale.y, rotation: model.rotation.clone() });
  }
  removeRemains(remains) {
    this.scene.remove(remains.wreck, remains.debris);
    remains.wreck.traverse(object => {
      object.geometry?.dispose();
      if (object.isInstancedMesh) object.dispose();
    });
    remains.shell?.dispose();
    remains.debris.dispose(); remains.debris.geometry.dispose(); remains.material.dispose();
  }
  advancePart(p, dt) {
    p.x += p.vx * dt;
    p.y += (p.vy - 7.5 * dt) * dt;
    p.z += p.vz * dt;
    p.vy -= 15 * dt;
    p.ax += p.spin * dt;
    p.ay += p.spin * .7 * dt;
    p.az += p.spin * .9 * dt;
    const floor = surfaceY(p.x, p.z) + p.sy * .5;
    if (p.y <= floor) {
      p.y = floor;
      if (p.bounces > 0 && Math.abs(p.vy) > .6) {
        p.vy = -p.vy * .36;
        p.vx *= .55;
        p.vz *= .55;
        p.spin *= .55;
        p.bounces--;
        this.emit('dust', { x: p.x, y: floor + .05, z: p.z }, { size: Math.max(.22, p.sx * .75), life: .4, vy: .3, color: 0x7e765c });
        this.emit('spark', { x: p.x, y: floor + .05, z: p.z }, { size: .06, life: .22, vy: random(.8, 2), vx: random(-1, 1), vz: random(-1, 1), gravity: 12, color: 0xffd47a });
      } else {
        p.moving = false;
        p.ax = (Math.random() - .5) * .2;
        p.az = (Math.random() - .5) * .2;
      }
    }
  }
  update(dt, camera) {
    this.time += dt;
    this.shake = Math.max(0, this.shake - dt);
    this.demolitionShake = Math.max(0, this.demolitionShake - dt);
    this.shockwaves = this.shockwaves.filter(wave => {
      wave.age += dt;
      if (wave.age >= .85) { this.removeShockwave(wave); return false; }
      const t = wave.age / .85;
      wave.mesh.scale.setScalar(wave.radius * Math.min(1, t * 2));
      wave.mesh.material.opacity = .8 * (1 - t);
      return true;
    });
    // A redraw at the same game time keeps even a terminal streak intact.
    if (dt > 0) {
      this.tracers.clear();
      this.projectiles = this.projectiles.filter(p => p.advance(this));
    }
    this.remains = this.remains.filter(r => {
      r.age += dt;
      if (r.age >= r.duration) { this.removeRemains(r); return false; }
      const collapse = 1 - Math.pow(1 - clamp(r.age / .6), 3);
      if (r.shell) {
        for (const mesh of r.folding) mesh.morphTargetInfluences[0] = collapse;
        r.model.scale.y = r.height * (1 - collapse * .58);
      } else if (r.heavy) {
        r.model.scale.y = r.height * (1 - collapse * (r.vehicle ? .35 : .75));
        r.model.rotation.z = r.rotation.z + collapse * (r.vehicle ? .16 : .06);
      } else {
        r.model.rotation.x = r.rotation.x - collapse * Math.PI / 2;
        r.model.position.y = collapse * .2;
      }
      r.material.opacity = clamp((r.duration - r.age) / 2);
      if (r.shell) r.shell.opacity = r.material.opacity;
      r.wreck.position.y = -Math.max(0, 1 - r.material.opacity) * .25;
      for (let i = 0; i < r.pieces.length; i++) {
        const p = r.pieces[i];
        // Ballistic debris settles once it reaches the ground.
        const flight = (p.vy + Math.sqrt(p.vy * p.vy + 20 * r.position.y)) / 10;
        const t = Math.min(r.age, flight);
        this.transform.position.set(r.position.x + p.vx * t,
          Math.max(p.size / 2, r.position.y + p.vy * t - 5 * t * t), r.position.z + p.vz * t);
        this.transform.rotation.set(t * p.spin, p.angle, t * p.spin * .7);
        this.transform.scale.set(p.size, p.size * .55, p.size * 1.4);
        this.transform.updateMatrix(); r.debris.setMatrixAt(i, this.transform.matrix);
      }
      r.debris.instanceMatrix.needsUpdate = true;
      r.emission += dt;
      if (r.heavy && r.age < 6 && r.emission > .12) {
        r.emission = 0;
        const size = r.scale * Math.min(1, (6 - r.age) / 2);
        this.burn(r.position, size);
        this.ground.scorch(r.position.x, r.position.z, r.scale * 1.5, .12, { heat: .6, passive: true });
      }
      return true;
    });
    this.arcs = this.arcs.filter(arc => {
      if (arc.fresh) arc.fresh = false;
      else arc.age += dt;
      if (arc.age >= arc.life) { this.removeArc(arc); return false; }
      const fade = 1 - arc.age / arc.life;
      const flicker = .65 + .35 * Math.sin(arc.age * 160);
      arc.haloMat.opacity = .82 * fade * flicker;
      arc.coreMat.opacity = .95 * fade * flicker;
      return true;
    });
    if (dt && this.fallenPieces.length) {
      const dirty = new Set();
      this.fallenPieces = this.fallenPieces.filter(p => {
        // Include long frames at 4x speed without skipping a ground impact.
        const steps = Math.ceil(dt * 60);
        for (let i = 0; i < steps && p.moving; i++) this.advancePart(p, dt / steps);
        if (p.bounces === 2 && Math.random() < .45) {
          this.emit('spark', { x: p.x, y: p.y, z: p.z }, { size: .12, stretch: 2.2, life: .16, color: 0xffd878 });
        }
        if (p.shape === 'section') {
          if (!p.moving) this.settleSection(p);
          else {
            p.mesh.position.set(p.x, p.y, p.z);
            p.mesh.rotation.set(p.ax, p.ay, p.az, 'YXZ');
          }
          return p.moving;
        }
        this.transform.position.set(p.x, p.y, p.z);
        this.transform.rotation.set(p.ax, p.ay, p.az);
        this.transform.scale.set(p.sx, p.sy, p.sz);
        this.transform.updateMatrix();
        p.mesh.setMatrixAt(p.slot, this.transform.matrix);
        dirty.add(p.mesh);
        return p.moving;
      });
      for (const mesh of dirty) mesh.instanceMatrix.needsUpdate = true;
    }
    this.ground.update(dt, (type, pos, opts) => this.emit(type, pos, opts));
    for (const batch of [this.smoke, this.glow]) {
      batch.particles = batch.particles.filter(p => {
        // Always draw the first muzzle flash, even on a long 4× frame.
        if (p.fresh) { p.fresh = false; return true; }
        p.age += dt;
        if (p.age >= p.life) return false;
        p.x += p.vx * dt; p.y += p.vy * dt; p.z += p.vz * dt;
        p.vy -= (p.gravity || 0) * dt;
        const floor = Math.max(-.16, surfaceY(p.x, p.z) + .03);
        if (p.bounces > 0 && p.y <= floor && p.vy < 0) {
          p.y = floor;
          p.vy = -p.vy * .45;
          p.vx *= .68;
          p.vz *= .68;
          p.bounces--;
        }
        return p.y > -.22;
      });
      // Transparent smoke is sorted back to front even within the single draw.
      if (batch === this.smoke) batch.particles.sort((a, b) =>
        camera.matrixWorldInverse.elements[2] * (a.x - b.x) +
        camera.matrixWorldInverse.elements[6] * (a.y - b.y) +
        camera.matrixWorldInverse.elements[10] * (a.z - b.z));
      batch.particles.forEach((p, i) => {
        const t = p.age / p.life;
        const smoke = batch === this.smoke;
        const size = p.size * (smoke ? .65 + t * 1.8 : p.type === 'flame' ? 1 - t * .65 : 1);
        this.transform.position.set(p.x, p.y, p.z);
        this.transform.quaternion.copy(camera.quaternion);
        if (p.type === 'spill') this.transform.rotation.set(-Math.PI / 2, 0, 0);
        if (p.axis || p.type === 'electric' || (p.type === 'spark' && p.stretch > 1)) {
          const e = camera.matrixWorldInverse.elements;
          const x = p.axis?.x ?? p.vx, y = p.axis?.y ?? p.vy, z = p.axis?.z ?? p.vz;
          const sx = e[0] * x + e[4] * y + e[8] * z;
          const sy = e[1] * x + e[5] * y + e[9] * z;
          this.transform.rotateZ(sx * sx + sy * sy > .04 ? Math.atan2(sy, sx) - Math.PI / 2 : (p.angle ?? 0));
        }
        this.transform.scale.set(size, size * p.stretch, 1);
        this.transform.updateMatrix(); batch.mesh.setMatrixAt(i, this.transform.matrix);
        this.color.setHex(p.color);
        if (p.type === 'flame') this.color.lerp(this.coolFlame, t).multiplyScalar(2);
        else if (p.type === 'spark' && p.stretch > 1) this.color.lerp(this.coolFlame, t);
        else if (p.type === 'electric') this.color.multiplyScalar(2.4);
        batch.mesh.setColorAt(i, this.color);
        const alpha = smoke ? Math.min(1, t * (p.axis ? 24 : 8)) * (1 - t) * .55
          : p.type === 'electric' ? (1 - t) * (.55 + .45 * Math.abs(Math.sin(p.age * 85 + i * 5)))
          : (1 - t) * .9;
        batch.alpha.setX(i, alpha * (p.opacity ?? 1));
      });
      batch.mesh.count = batch.particles.length;
      batch.mesh.instanceMatrix.needsUpdate = true;
      batch.mesh.instanceColor.needsUpdate = true; batch.alpha.needsUpdate = true;
    }
  }
  clear() {
    this.time = 0;
    for (const wave of this.shockwaves) this.removeShockwave(wave);
    this.shockwaves = [];
    for (const arc of this.arcs) this.removeArc(arc);
    this.arcs = [];
    this.tracers.clear();
    for (const r of this.remains) this.removeRemains(r);
    this.projectiles = []; this.remains = []; this.shake = 0; this.demolitionShake = 0;
    for (const piece of this.sections) this.removeSection(piece);
    this.sections = [];
    this.fallenPieces = [];
    for (const pool of Object.values(this.fallenBatches)) {
      pool.cursor = 0; pool.mesh.count = 0; pool.mesh.instanceMatrix.needsUpdate = true;
    }
    for (const batch of [this.smoke, this.glow]) { batch.particles = []; batch.mesh.count = 0; }
    this.ground.clear();
  }
  dispose() {
    this.clear();
    this.tracers.dispose();
    this.ground.dispose();
    for (const pool of Object.values(this.fallenBatches)) {
      this.scene.remove(pool.mesh); pool.mesh.dispose(); pool.mesh.geometry.dispose();
    }
    this.sectionMaterial.dispose();
    this.fallenMaterial.dispose();
    this.fallenMap.dispose();
    this.fallenBump.dispose();
    for (const batch of [this.smoke, this.glow]) {
      this.scene.remove(batch.mesh); batch.mesh.dispose(); batch.mesh.geometry.dispose();
      batch.mesh.material.dispose(); batch.texture.dispose();
    }
  }
}
