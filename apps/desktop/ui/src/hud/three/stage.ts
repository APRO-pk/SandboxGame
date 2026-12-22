/*
  Shared Three.js stage helper for the live HUD scenes: one place for the
  renderer/camera/controls boilerplate, screen projection and the reduced-motion
  check, so each scene component stays focused on its own geometry.
*/
import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';

export interface StageOpts {
  fov?: number;
  camPos: [number, number, number];
  target?: [number, number, number];
  autoRotate?: boolean;
  autoRotateSpeed?: number;
  minD?: number;
  maxD?: number;
  maxPolar?: number;
  shadows?: boolean;
  exposure?: number;
  far?: number;
}

export interface Stage {
  scene: THREE.Scene;
  camera: THREE.PerspectiveCamera;
  renderer: THREE.WebGLRenderer;
  controls: OrbitControls;
  resize(): void;
  dispose(): void;
}

export function prefersReduced(): boolean {
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

/** Project a world point to CSS pixel coordinates of the stage. */
export function projView(v: THREE.Vector3, camera: THREE.Camera, w: number, h: number) {
  const p = v.clone().project(camera);
  return { x: (p.x * 0.5 + 0.5) * w, y: (-p.y * 0.5 + 0.5) * h, visible: p.z < 1 };
}

export function createStage(wrap: HTMLElement, o: StageOpts): Stage {
  const W = wrap.clientWidth, H = wrap.clientHeight;
  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(o.fov ?? 42, W / H, 0.1, o.far ?? 400);
  camera.position.set(...o.camPos);

  const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
  renderer.setSize(W, H);
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = o.exposure ?? 1.1;
  if (o.shadows) {
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
  }
  wrap.appendChild(renderer.domElement);

  const controls = new OrbitControls(camera, renderer.domElement);
  controls.enableDamping = true;
  controls.dampingFactor = 0.06;
  if (o.target) controls.target.set(...o.target);
  if (o.minD !== undefined) controls.minDistance = o.minD;
  if (o.maxD !== undefined) controls.maxDistance = o.maxD;
  if (o.maxPolar !== undefined) controls.maxPolarAngle = o.maxPolar;
  controls.autoRotate = !!o.autoRotate;
  controls.autoRotateSpeed = o.autoRotateSpeed ?? 0.4;

  const resize = () => {
    const w = wrap.clientWidth, h = wrap.clientHeight;
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    renderer.setSize(w, h);
  };

  const dispose = () => {
    renderer.dispose();
    renderer.domElement.remove();
  };

  return { scene, camera, renderer, controls, resize, dispose };
}

/** Standard three-point studio lighting; returns the shadow-casting key light. */
export function studioLights(scene: THREE.Scene, opts?: { key?: number; ambient?: number; shadow?: boolean }) {
  scene.add(new THREE.AmbientLight(opts?.ambient ?? 0xa2c8ea, 0.55));
  const key = new THREE.DirectionalLight(opts?.key ?? 0xfff4e6, 1.3);
  key.position.set(16, 26, 14);
  if (opts?.shadow) {
    key.castShadow = true;
    key.shadow.mapSize.set(2048, 2048);
    key.shadow.camera.near = 2;
    key.shadow.camera.far = 70;
    const d = 18;
    key.shadow.camera.left = -d; key.shadow.camera.right = d;
    key.shadow.camera.top = d; key.shadow.camera.bottom = -d;
    key.shadow.bias = -0.0006;
  }
  scene.add(key);
  const fill = new THREE.DirectionalLight(0x56b4e9, 0.42);
  fill.position.set(-18, 12, 10);
  scene.add(fill);
  const rim = new THREE.DirectionalLight(0x56b4e9, 0.5);
  rim.position.set(-12, 14, -18);
  scene.add(rim);
  return key;
}
