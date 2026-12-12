import * as THREE from './three.module.js';
import { isDamageSurface } from './damage.js';

// Presentation only. Each family has one cue from release through contact.
// Width is the full soft edge of the streak, not its bright center.
const PROFILES = {
  rifle:   { flash: .95, width: .32, length: 4.5, speed: 160, lift: 0,   weight: .24, color: 0xffd18a },
  command: { flash: 1.3, width: .43, length: 5,   speed: 150, lift: 0,   weight: .35, color: 0xffb95c },
  rocket:  { flash: 1.6, width: .82, length: 2,   speed: 43,  lift: .58, weight: .8,  color: 0xff8039, scar: .85 },
  cannon:  { flash: 2.2, width: .63, length: 3.3, speed: 88,  lift: .28, weight: 1,   color: 0xffa442, scar: 1.1 },
  gun:     { flash: 2.7, width: .78, length: 4,   speed: 97,  lift: .35, weight: 1.3, color: 0xff923a, scar: 1.7 },
};
const UNIT_SOUNDS = { soldier: 'rifle', rocket: 'rocket', tank: 'cannon' };
const ray = new THREE.Raycaster();
const normalMatrix = new THREE.Matrix3();
const axis = new THREE.Vector3();
const up = new THREE.Vector3(0, 1, 0);

// Sample the posed model once, never the generous click target or the health
// bar. Leave a small gap so the depth-tested contact flash clears the surface.
function contact(model, start, end, normal) {
  model.updateWorldMatrix(true, true);
  ray.set(start, axis.subVectors(end, start).normalize());
  ray.far = start.distanceTo(end);
  const hits = [];
  model.traverseVisible(mesh => {
    if (isDamageSurface(mesh, model)) mesh.raycast(ray, hits);
  });
  let first;
  for (const hit of hits) if (!first || hit.distance < first.distance) first = hit;
  if (!first) return;
  normal.copy(first.face.normal).applyNormalMatrix(normalMatrix.getNormalMatrix(first.object.matrixWorld));
  end.copy(first.point).addScaledVector(normal, .04);
}

export class Projectile {
  constructor(shot, muzzle, victim, launchTime) {
    this.fromUnit = shot.source_is_unit;
    this.sound = this.fromUnit ? UNIT_SOUNDS[shot.kind]
      : shot.kind === 'soldier' ? 'command' : 'gun';
    const profile = this.profile = PROFILES[this.sound];
    this.rocket = this.sound === 'rocket';
    this.surface = !victim ? (shot.target_is_unit ? 'soft' : 'masonry')
      : victim.damage.isFacility ? 'masonry'
      : victim.kind === 'soldier' || victim.kind === 'rocket' ? 'soft' : 'metal';
    this.victim = victim;

    const start = this.start = new THREE.Vector3(shot.x, shot.source_y, shot.z);
    const end = this.end = new THREE.Vector3(shot.target_x, shot.target_y, shot.target_z);
    const direction = this.direction = end.clone().sub(start).normalize();
    if (muzzle) muzzle.getWorldPosition(start);
    else {
      // Command Center roof or a shooter missing from the new snapshot.
      const offset = this.sound === 'command' ? 2 : shot.kind === 'tank' ? 3.1 : 1.15;
      start.addScaledVector(direction, Math.min(offset, start.distanceTo(end) * .45));
    }
    this.normal = direction.clone().negate();
    const center = victim?.group.position;
    if (victim?.group.visible && Math.hypot(center.x - end.x, center.z - end.z) < 3) {
      const model = victim.group.children[0];
      end.copy(center);
      end.y = model.position.y + shot.target_y * model.scale.y;
      contact(model, start, end, this.normal);
      if (victim.isUnit) this.offset = end.clone().sub(center);
    }
    // A close target can be inside the shooter's silhouette.
    this.visible = this.forward(end);
    if (this.visible) direction.subVectors(end, start).normalize();
    this.distance = start.distanceTo(end);
    this.duration = THREE.MathUtils.clamp(this.distance / profile.speed, profile.scar ? .1 : .065, this.rocket ? .38 : .24);
    this.arrival = launchTime + this.duration;
    this.head = start.clone();
    this.tail = start.clone();
    this.trail = 0;
    this.scar = null;
    if (profile.scar && shot.target_is_unit) {
      this.scar = { x: end.x, z: end.z };
    } else if (profile.scar && Math.random() < .35) {
      // Only occasional short rounds mark the ground outside a building.
      // Measure from its center, not the nearer wall.
      const short = 4.5 + Math.random() * 2;
      this.scar = { x: shot.target_x - direction.x * short + Math.random() * 3 - 1.5,
        z: shot.target_z - direction.z * short + Math.random() * 3 - 1.5 };
    }
  }

  forward(point) {
    return (point.x - this.start.x) * this.direction.x + (point.z - this.start.z) * this.direction.z > 0;
  }

  follow() {
    if (!this.offset) return;
    const { group } = this.victim;
    // Carry only a short, continuous translation. Never follow a placement
    // jump, garrison or later redeployment, or drag already emitted smoke.
    const next = axis.addVectors(group.position, this.offset);
    if (!group.visible || next.distanceToSquared(this.end) > 9 || !this.forward(next)) {
      this.offset = null;
      return;
    }
    this.end.copy(next);
    if (this.scar) {
      this.scar.x = this.end.x;
      this.scar.z = this.end.z;
    }
  }

  sample(point, progress) {
    point.lerpVectors(this.start, this.end, progress);
    point.y += 4 * this.profile.lift * Math.min(1, this.distance / 14) * progress * (1 - progress);
  }

  smokeTrail(effects, t, progress) {
    // Sample by distance even when the frame skips the entire flight.
    // Invert the easing curve so each puff has the age it would have at 60 Hz.
    const spacing = effects.compact ? .85 : .55;
    for (; this.trail < progress * this.distance; this.trail += spacing) {
      const s = this.trail / this.distance;
      this.sample(axis, s);
      const age = (t - (Math.sqrt(.65 ** 2 + 1.4 * s) - .65) / .7) * this.duration;
      const vx = .28 + Math.random() * .4, vy = .25 + Math.random() * .55, vz = Math.random() - .5;
      axis.x += vx * age; axis.y += vy * age; axis.z += vz * age;
      effects.emit('smoke', axis, { size: .82 + Math.random() * .35, life: .65 + Math.random() * .4,
        axis: this.direction, stretch: spacing * 3.2, opacity: .8,
        color: 0xd5ccba, vx, vy, vz, age, fresh: true });
    }
  }

  advance(effects) {
    this.follow();
    const arrived = effects.time >= this.arrival || this.victim?.destroyed;
    const t = arrived ? 1 : Math.max(0, 1 - (this.arrival - effects.time) / this.duration);
    const progress = this.rocket ? t * (.65 + .35 * t) : t;
    if (this.visible && progress > 0) {
      this.sample(this.head, progress);
      // Short crossings still read as discrete rounds instead of beams.
      const span = Math.min(.48, this.profile.length / this.distance);
      this.sample(this.tail, Math.max(0, progress - span));
      if (this.rocket && !effects.reducedMotion.matches) this.smokeTrail(effects, t, progress);
      effects.tracers.draw(this, arrived);
    }
    // A lethal volley shares the existing wreck/collapse or demolition cue.
    if (arrived && !this.victim?.destroyed) effects.impact(this);
    return !arrived;
  }
}

// One camera-facing strip per shot. Expand in view space to retain depth
// testing and a readable minimum width when zoomed out to the full map.
function streaks(capacity) {
  const geo = new THREE.InstancedBufferGeometry().copy(new THREE.PlaneGeometry(1, 1));
  for (const [name, size] of [['head', 3], ['tail', 3], ['tint', 3], ['width', 1]]) {
    geo.setAttribute(name, new THREE.InstancedBufferAttribute(new Float32Array(capacity * size), size)
      .setUsage(THREE.DynamicDrawUsage));
  }
  const material = new THREE.ShaderMaterial({
    uniforms: { pixel: { value: .1 } },
    vertexShader: `
      attribute vec3 head, tail, tint;
      attribute float width;
      uniform float pixel;
      varying vec2 vUv;
      varying vec3 vTint;
      void main() {
        vec4 a = modelViewMatrix * vec4(tail, 1.);
        vec4 b = modelViewMatrix * vec4(head, 1.);
        vec2 delta = b.xy - a.xy;
        vec2 along = delta / max(.0001, length(delta));
        vec4 p = mix(a, b, uv.x);
        p.xy += vec2(-along.y, along.x) * position.y * max(width, 3.5 * pixel);
        gl_Position = projectionMatrix * p;
        vUv = uv;
        vTint = tint;
      }`,
    fragmentShader: `
      varying vec2 vUv;
      varying vec3 vTint;
      void main() {
        float x = vUv.x;
        float r = abs(2. * vUv.y - 1.) / (.45 + .55 * x);
        float core = 1. - smoothstep(.08, .36, r);
        float halo = 1. - smoothstep(.0, 1., r);
        float fade = sqrt(x) * (1. - smoothstep(.96, 1., x));
        gl_FragColor = vec4(mix(vTint, vec3(1., .94, .72), core * x), fade * (.46 * halo + .58 * core));
        #include <colorspace_fragment>
      }`,
    transparent: true, depthWrite: false, blending: THREE.AdditiveBlending,
  });
  const mesh = new THREE.Mesh(geo, material);
  mesh.renderOrder = 2;
  return mesh;
}

export class Tracers {
  constructor(scene, capacity) {
    this.streaks = streaks(capacity);
    // A shaded, banded silhouette in front of the rocket's luminous exhaust.
    const body = new THREE.LatheGeometry([[0, -1], [.11, -1], [.14, -.85], [.14, -.4],
      [.14, -.34], [.14, -.23], [0, 0]].map(([x, y]) => new THREE.Vector2(x, y)), 8);
    const colors = [], color = new THREE.Color();
    for (let i = 0; i < body.attributes.position.count; i++) {
      const y = body.attributes.position.getY(i);
      color.setHex(y > -.33 ? 0x343936 : y > -.45 ? 0xe9a235 : 0x666758);
      colors.push(color.r, color.g, color.b);
    }
    body.setAttribute('color', new THREE.Float32BufferAttribute(colors, 3));
    this.rockets = new THREE.InstancedMesh(body,
      new THREE.MeshStandardMaterial({ vertexColors: true, metalness: .48, roughness: .45 }), capacity);
    this.rockets.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
    this.streaks.frustumCulled = this.rockets.frustumCulled = false;
    this.transform = new THREE.Object3D();
    this.color = color;
    scene.add(this.streaks, this.rockets);
    this.clear();
  }

  setPixelSize(size) {
    this.streaks.material.uniforms.pixel.value = size;
  }

  clear() {
    this.streaks.geometry.instanceCount = this.rockets.count = 0;
  }

  draw(shot, arriving) {
    const { head, tail, profile } = shot;
    const geo = this.streaks.geometry, attrs = geo.attributes;
    const slot = geo.instanceCount++;
    axis.copy(head);
    if (shot.rocket && !arriving) {
      const body = this.transform;
      body.position.copy(head);
      body.scale.y = Math.min(1, head.distanceTo(tail) * .65);
      body.quaternion.setFromUnitVectors(up, axis.sub(tail).normalize());
      body.updateMatrix();
      this.rockets.setMatrixAt(this.rockets.count++, body.matrix);
      this.rockets.instanceMatrix.needsUpdate = true;
      axis.multiplyScalar(-body.scale.y).add(head);
    }
    attrs.head.setXYZ(slot, axis.x, axis.y, axis.z);
    attrs.tail.setXYZ(slot, tail.x, tail.y, tail.z);
    this.color.setHex(profile.color);
    attrs.tint.setXYZ(slot, this.color.r, this.color.g, this.color.b);
    attrs.width.setX(slot, profile.width);
    attrs.head.needsUpdate = attrs.tail.needsUpdate = attrs.tint.needsUpdate = attrs.width.needsUpdate = true;
  }

  dispose() {
    for (const mesh of [this.streaks, this.rockets]) {
      mesh.removeFromParent();
      mesh.geometry.dispose();
      mesh.material.dispose();
    }
    this.rockets.dispose();
  }
}
