// Low-poly geometry per Kind (three axes: y up). Built once per range in applyStatic.
import {
  BoxGeometry,
  BufferGeometry,
  ConeGeometry,
  CylinderGeometry,
  Float32BufferAttribute,
  IcosahedronGeometry,
  OctahedronGeometry,
} from 'three/webgpu';
import { Kind } from '@repo/contract';

/** Concatenates non-indexed copies (positions + normals only). */
function merge(parts: BufferGeometry[]): BufferGeometry {
  const flat = parts.map((g) => (g.index ? g.toNonIndexed() : g));
  let n = 0;
  for (const g of flat) n += g.getAttribute('position').count;
  const pos = new Float32Array(n * 3);
  const nor = new Float32Array(n * 3);
  let at = 0;
  for (const g of flat) {
    const p = g.getAttribute('position');
    const q = g.getAttribute('normal');
    pos.set(p.array as Float32Array, at * 3);
    nor.set(q.array as Float32Array, at * 3);
    at += p.count;
  }
  const out = new BufferGeometry();
  out.setAttribute('position', new Float32BufferAttribute(pos, 3));
  out.setAttribute('normal', new Float32BufferAttribute(nor, 3));
  return out;
}

/** Player: body cylinder (radius 0.5, the sim radius) + a nose cone along +x (sim rot 0). */
function player(): BufferGeometry {
  const body = new CylinderGeometry(0.5, 0.5, 1, 12, 1, false).translate(0, 0.5, 0);
  const nose = new ConeGeometry(0.22, 0.5, 6).rotateZ(-Math.PI / 2).translate(0.62, 0.6, 0);
  return merge([body, nose]);
}

/** Zone avatar or monster: a capsule-ish body with a nose along +x (P11 replaces these with the
 *  pencil look's models). */
function zoneBody(radius: number, height: number): BufferGeometry {
  const body = new CylinderGeometry(radius, radius, height, 10, 1, false).translate(0, height / 2, 0);
  const nose = new ConeGeometry(radius * 0.44, radius, 6)
    .rotateZ(-Math.PI / 2)
    .translate(radius * 1.24, height * 0.6, 0);
  return merge([body, nose]);
}

export function geometryFor(kind: number): BufferGeometry {
  switch (kind) {
    case Kind.Player:
      return player();
    case Kind.Projectile:
      return new IcosahedronGeometry(0.18, 0);
    case Kind.DecoRock:
      return new IcosahedronGeometry(0.45, 0).scale(1, 0.6, 1);
    case Kind.DecoTree:
      return new ConeGeometry(0.5, 1.6, 6).translate(0, 0.8, 0);
    case Kind.DecoCrate:
      return new BoxGeometry(0.6, 0.6, 0.6).translate(0, 0.3, 0);
    case Kind.DecoCrystal:
      return new OctahedronGeometry(0.35, 0).scale(1, 1.6, 1).translate(0, 0.55, 0);
    case Kind.ZoneAvatar:
      return zoneBody(0.5, 1.8);
    case Kind.ZoneMonster:
      return zoneBody(0.6, 1.4);
    case Kind.ZoneNpc:
      return new CylinderGeometry(0.45, 0.55, 1.8, 8).translate(0, 0.9, 0);
    case Kind.ZoneDrop:
      return new OctahedronGeometry(0.3, 0).translate(0, 0.35, 0);
    case Kind.ZoneMissile:
      return new IcosahedronGeometry(0.25, 0).translate(0, 1, 0);
    case Kind.ZoneArea:
      return new CylinderGeometry(2, 2, 0.08, 16).translate(0, 0.04, 0);
    default:
      return new BoxGeometry(0.3, 0.3, 0.3);
  }
}
