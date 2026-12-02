// The mesh compare harness's metrics (issue #338, P0a): identical images pass, a deliberate perturbation fails.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import {
  chamfer,
  compareImages,
  coverageMask,
  cropImg,
  depthDiff,
  distanceTransform,
  edgeMask,
  flipApprox,
  iou,
  judge,
  luma,
  maskBounds,
  perturb,
  regionDeltaE,
  ssim,
  type Img,
} from '../src/dev/compare/metrics.ts';

const W = 64;
const H = 48;

/** Paper with a filled red disc and a dark ring: a figure with an ink line. */
function figure(cx = 32, cy = 24, fill: [number, number, number] = [200, 60, 50]): Img {
  const data = new Uint8Array(W * H * 4);
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const d = Math.hypot(x - cx, y - cy);
      const o = (y * W + x) * 4;
      const c = d < 10 ? fill : d < 12 ? [30, 30, 40] : [232, 226, 212];
      data[o] = c[0] as number;
      data[o + 1] = c[1] as number;
      data[o + 2] = c[2] as number;
      data[o + 3] = 255;
    }
  }
  return { w: W, h: H, data };
}
const paper = (): Img => {
  const f = figure(-100, -100);
  return f;
};

test('identical images: every metric is perfect and the case passes', () => {
  const a = figure();
  const m = coverageMask(a, paper());
  const { metrics } = compareImages({ a, b: figure(), maskA: m, maskB: m });
  assert.equal(metrics.iou, 1);
  assert.ok(metrics.ssim > 0.9999);
  assert.equal(metrics.flip, 0);
  assert.equal(metrics.chamfer, 0);
  assert.ok((metrics.deltaE ?? 1) < 1e-6);
  assert.ok(judge(metrics).pass);
});

test('a 2 px shift and a tint fail the case on several metrics', () => {
  const a = figure();
  const b = perturb(a);
  const empty = paper();
  const { metrics } = compareImages({
    a,
    b,
    maskA: coverageMask(a, empty),
    maskB: coverageMask(b, perturb(empty)),
  });
  const { verdict, pass } = judge(metrics);
  assert.equal(pass, false);
  assert.equal(verdict.ssim, 'fail');
  assert.equal(verdict.iou, 'fail');
  assert.ok(metrics.flip > 0);
});

test('iou counts the overlap of two masks and treats two empty masks as equal', () => {
  const a = new Uint8Array([1, 1, 0, 0]);
  const b = new Uint8Array([0, 1, 1, 0]);
  assert.equal(iou(a, b), 1 / 3);
  assert.equal(iou(new Uint8Array(4), new Uint8Array(4)), 1);
});

test('maskBounds pads and clamps, cropImg cuts it out', () => {
  const m = new Uint8Array(W * H);
  m[5 * W + 3] = 1;
  const r = maskBounds(m, W, H, 4);
  assert.deepEqual(r, { x: 0, y: 1, w: 8, h: 9 });
  assert.equal(maskBounds(new Uint8Array(W * H), W, H), null);
  const c = cropImg(figure(), { x: 10, y: 4, w: 8, h: 6 });
  assert.equal(c.data.length, 8 * 6 * 4);
});

test('depthDiff only looks inside the mask', () => {
  const a = { w: 2, h: 1, data: new Float32Array([1, 5]) };
  const b = { w: 2, h: 1, data: new Float32Array([1.5, 9]) };
  const d = depthDiff(a, b, new Uint8Array([1, 0]));
  assert.equal(d.mean, 0.5);
  assert.equal(d.max, 0.5);
});

test('ssim is 1 for equal planes and drops for shifted ones', () => {
  const a = luma(figure());
  assert.ok(ssim(a, a).mean > 0.9999);
  assert.ok(ssim(a, luma(perturb(figure()))).mean < 0.95);
});

test('chamfer: distance transform and the shifted ring', () => {
  const m = new Uint8Array(5 * 1);
  m[0] = 1;
  const d = distanceTransform(m, 5, 1);
  assert.deepEqual([...d], [0, 1, 2, 3, 4]);
  const a = edgeMask(figure());
  const b = edgeMask(figure(34, 24));
  const c = chamfer(a, b, W, H);
  assert.ok(c > 0.1 && c < 3, `chamfer ${c}`);
  assert.equal(chamfer(new Uint8Array(4), new Uint8Array([1, 0, 0, 0]), 2, 2), Infinity);
  assert.equal(chamfer(new Uint8Array(4), new Uint8Array(4), 2, 2), 0);
});

test('regionDeltaE finds the colour drift of the biggest region', () => {
  const a = figure();
  const b = figure(32, 24, [230, 60, 50]);
  const mask = coverageMask(a, paper());
  const r = regionDeltaE(a, b, mask);
  assert.ok(r.regions.length >= 1);
  assert.ok(r.worst > 4, `worst ${r.worst}`);
  assert.equal(regionDeltaE(a, a, mask).worst, 0);
});

test('flipApprox grows with the difference', () => {
  const a = figure();
  assert.equal(flipApprox(a, a).mean, 0);
  const small = flipApprox(a, figure(32, 24, [205, 60, 50])).mean;
  const big = flipApprox(a, perturb(a, { dx: 3, dy: 0, tint: 1.2 })).mean;
  assert.ok(big > small);
});
