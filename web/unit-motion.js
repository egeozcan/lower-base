import * as THREE from './three.module.js';
import { surfaceY } from './terrain-damage.js';

const TURN_RATE = { tank: 2.6, collector: 3.2, demolition: 3.6 };
const TAU = Math.PI * 2;
export const CRUTCH_LENGTH = 1.24;
const wrapAngle = angle => Math.atan2(Math.sin(angle), Math.cos(angle));
const approach = (current, target, step) => current + THREE.MathUtils.clamp(wrapAngle(target - current), -step, step);
const damp = (from, to, dt, rate) => from + (to - from) * (1 - Math.exp(-rate * dt));

export function motionState(id) {
  // Start squads out of phase, including their idle animation.
  const phase = (id * .618034) % 1;
  return { phase, gait: phase, speed: 0, placed: false, hurt: 0, dust: 0,
    pitch: 0, roll: 0, heading: undefined, aimYaw: 0, aimUntil: 0, firedAt: -Infinity };
}

// Mesh vertices and accessories use the same rest coordinates. Rotate the joint
// about (0, height, 0) without having to transform their geometry each frame.
function pivot(joint, height, pitch, yaw = 0, roll = 0) {
  joint.rotation.set(pitch, yaw, roll, 'YXZ');
  joint.position.set(0, -height, 0).applyQuaternion(joint.quaternion);
  joint.position.y += height;
}

const HIP = .8, BONE = .38, ANKLE = HIP - 2 * BONE;
function poseLeg(leg, phase, stride, weight, hipLift, idleOffset, injury) {
  // Over the planted part of a stride the foot travels backward exactly as
  // far as the model travels forward. Ease it forward during the swing.
  // A limp shortens the time on the injured side while keeping its planted
  // speed equal to the ground speed.
  const contact = .28 - .056 * injury;
  phase = (phase + 1 - .028 * injury) % 1;
  const swing = Math.max(0, (phase - contact) / (1 - contact));
  const reach = stride * contact * .5;
  const forward = phase < contact ? reach - phase * stride : -reach * Math.cos(Math.PI * swing);
  const lift = Math.sin(Math.PI * swing) ** 2;
  const z = forward * weight + idleOffset * (1 - weight);
  const y = HIP + hipLift - .13 - lift * weight * (.31 - injury * .16);
  // Two equal-length segments reach from hip to ankle, knee bent forward.
  const bend = Math.acos(Math.min(1, Math.hypot(y, z) / (2 * BONE)));
  const thigh = Math.atan2(z, y) + bend;
  pivot(leg.thigh, HIP, thigh);
  leg.thigh.position.y += hipLift;
  pivot(leg.shin, HIP - BONE, -2 * bend);
  pivot(leg.boot, .13, 2 * bend - thigh - .44 * weight * lift * Math.cos(Math.PI * swing));
  leg.boot.position.y -= .13 - ANKLE;
}

function poseInfantry(entity, model, item, step, amount, frame) {
  const { time, reduced } = frame;
  const { legs, body, arms, crutch } = model.userData.rig;
  const rocket = item.kind === 'rocket';
  const kick = recoil(time - entity.firedAt, rocket ? .34 : .22, reduced);
  const side = Math.sign(entity.list), hurt = entity.hurt;
  const stride = (rocket ? 2.45 : 2.7) * (1 - .18 * hurt);
  entity.gait = (entity.gait + step / stride) % 1;
  const weight = reduced ? 0 : amount;
  const sway = Math.cos((entity.gait - .14) * TAU);
  const limp = Math.max(0, -side * sway) * hurt;
  const breathe = reduced ? 0 : Math.sin(time * 3.3 + entity.phase * TAU) * (1 - amount);
  const hipLift = -hurt * .055 + weight * (.045 - sway * sway * .126 - limp * .08);
  for (let i = 0; i < 2; i++) {
    const sign = i * 2 - 1;
    const injury = sign === side ? hurt : 0;
    poseLeg(legs[i], (entity.gait + i * .5) % 1, stride, weight, hipLift, sign * .095, injury);
  }
  const twist = Math.sin((entity.gait - .14) * TAU) * weight;
  pivot(body, HIP, -.17 * weight - .21 * hurt + .018 * breathe + .085 * kick,
    twist * (rocket ? .09 : .16), .09 * side * hurt + (.06 * sway + .13 * side * limp) * weight);
  body.position.y += hipLift + .013 * breathe;
  body.position.x -= .055 * sway * weight;
  // Follow the shoulder as the body dips, angling the rigid support back
  // enough to leave the tip on the ground.
  if (entity.fraction <= .25) {
    crutch.position.set(rocket ? -.66 : -.44, 1.14, -.02).applyQuaternion(body.quaternion).add(body.position);
    crutch.rotation.x = -Math.acos(Math.min(1, (crutch.position.y - .04) / CRUTCH_LENGTH));
  }
  const carry = time < entity.aimUntil ? 0 : weight;
  pivot(arms, rocket ? 1.48 : 1.3, (rocket ? .05 : .13) * kick - carry * (rocket ? .06 : .26)
    + .055 * twist, -.13 * twist, -.05 * twist);
  arms.position.z += (rocket ? .09 : .15) * kick;
  model.position.y = surfaceY(item.x, item.z);
}

const DUST_BASE = new THREE.Color(0xa1977a), DUST_SOOT = new THREE.Color(0x3e3830), dustColor = new THREE.Color();
function poseVehicle(entity, model, item, amount, state, frame) {
  const { dt, time, effects, compact, reduced } = frame;
  const list = entity.list * entity.hurt, turret = model.userData.turret;
  const shudder = state === 2 ? (Math.sin(time * 55 + entity.list * 90) + .4 * Math.sin(time * 130)) * .012
    : state === 1 ? Math.sin(time * 38 + entity.list * 90) * .004 : 0;
  const terrain = effects.ground.sample(item.x, item.z, model.rotation.y);
  const motion = reduced ? 0 : 1;
  model.position.y = Math.abs(list) * .25 + terrain.y + motion * (Math.sin(entity.gait * 2.3) * .035 * amount + shudder);
  model.rotation.x = terrain.pitch + motion * (Math.sin(entity.gait * 1.7) * .015 * amount + shudder + entity.pitch);
  model.rotation.z = list + terrain.roll + motion * entity.roll;
  if (turret) {
    const kick = recoil(time - entity.firedAt, .4, reduced);
    model.userData.slide.position.z = .5 * kick;
    model.rotation.x += .048 * Math.cos(turret.rotation.y) * kick;
    model.rotation.z -= .048 * Math.sin(turret.rotation.y) * kick;
  }
  entity.dust += dt * amount * motion;
  if (entity.dust > (compact ? .2 : .1) && entity.group.visible) {
    entity.dust = 0;
    const back = item.kind === 'tank' ? 1.5 : 1.9, yaw = model.rotation.y;
    const tint = terrain.soot > 0 ? dustColor.copy(DUST_BASE).lerp(DUST_SOOT, terrain.soot * .85).getHex() : 0xa1977a;
    effects.emit('dust', { x: item.x + Math.sin(yaw) * back, y: .25, z: item.z + Math.cos(yaw) * back },
      { size: (.8 + Math.random() * .5) * (1 + terrain.soot * .35), life: .7 + Math.random() * .4, vx: (Math.random() - .5) * .6,
        vy: .35, vz: (Math.random() - .5) * .6, color: tint });
  }
}

// A shot is already in progress when its snapshot arrives. Show the impulse
// immediately, then ease back past rest and settle, even at low frame rates.
function recoil(age, duration, reduced) {
  if (reduced || age >= duration) return 0;
  const t = age / duration;
  return (1 - t) ** 2 * Math.cos(4.2 * t);
}

export function animateModel(entity, item, shot, state, frame) {
  const { dt, time, reduced } = frame;
  const model = entity.group.children[0], { turret, rig } = model.userData;
  if (shot) {
    entity.firedAt = time;
    entity.aimUntil = time + (turret ? 2.6 : 1.4);
    entity.aimYaw = Math.atan2(shot.x - shot.target_x, shot.z - shot.target_z);
  }
  if (item.kind === 'emplacement') {
    model.rotation.y = item.facing;
    model.userData.slide.position.z = .62 * recoil(time - entity.firedAt, .46, reduced);
    return;
  }
  const dx = item.x - entity.group.position.x, dz = item.z - entity.group.position.z;
  const distance = Math.hypot(dx, dz);
  const continuous = entity.placed && item.state !== 'garrison' && distance < 3;
  entity.placed = item.state !== 'garrison';
  const step = continuous ? distance : 0;
  if (!continuous) {
    entity.speed = entity.pitch = entity.roll = entity.dust = 0;
    entity.heading = undefined;
    if (!shot) {
      entity.firedAt = -Infinity;
      entity.aimUntil = 0;
    }
  }
  const speed = dt > 0 ? Math.min(9, step / dt) : 0;
  const previous = entity.speed, yaw = model.rotation.y;
  entity.speed = damp(previous, speed, dt, 14);
  if (step > .002) {
    entity.heading = Math.atan2(-dx, -dz);
    if (rig && !shot) entity.aimUntil = 0;
  }
  const aiming = time < entity.aimUntil;
  const desired = aiming && !turret ? entity.aimYaw : entity.heading;
  if (shot && rig) model.rotation.y = entity.aimYaw;
  else if (desired !== undefined && !item.unload_progress) model.rotation.y = approach(yaw, desired, (TURN_RATE[item.kind] || 9) * dt);
  if (turret) {
    const relative = aiming ? wrapAngle(entity.aimYaw - model.rotation.y) : 0;
    turret.rotation.y = shot ? relative : approach(turret.rotation.y, relative, 4.5 * dt);
  }
  entity.hurt = damp(entity.hurt, state / 2, dt, 4);
  const amount = Math.min(1, entity.speed / 2);
  if (rig) {
    poseInfantry(entity, model, item, step, amount, frame);
  } else {
    entity.gait += step * 1.6;
    entity.pitch = damp(entity.pitch, (speed - previous) * .016, dt, 8);
    entity.roll = damp(entity.roll, dt ? -wrapAngle(model.rotation.y - yaw) / dt * .018 * amount : 0, dt, 7);
    poseVehicle(entity, model, item, amount, state, frame);
  }
}
