// C122: one engine on a three.js canvas (WebGPU, or WebGL2 where there is none). Draws
// only when something changed. Appearance only: nothing here goes into the physics.
import { ACESFilmicToneMapping, Box3, Color, Frustum, Group, Matrix4, Mesh, type MeshStandardMaterial, PerspectiveCamera, PMREMGenerator, Raycaster, Scene, Vector2, Vector3, WebGPURenderer } from 'three/webgpu';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { type PartLabel, partLabel } from './labels';
import { type Errors, type Level, LEVELS, farthestOff, levelFor, pixelSize } from './level';

export type EngineName = 'raptor3' | 'rvac3';
/** What is on the screen now. */
export type View = { readonly engine: EngineName; readonly level: Level; readonly errorPx: number; readonly distance: number; readonly parts: readonly PartLabel[] };
type Model = { readonly group: Group; readonly parts: readonly { readonly mesh: Mesh; readonly label: PartLabel; readonly box: Box3 }[]; readonly error: number };
type Loaded = { readonly engine: EngineName; readonly models: Readonly<Record<Level, Model>>; readonly errors: Errors; readonly box: Box3 };

const VERTICAL_DEG = 50;
/** Strength of the surroundings that light the engine; a drawing choice. */
const LIGHT = 0.7;
const NEAREST_M = 0.3;
const FARTHEST_M = 400;
/** A press that moves less than this is a click, not a turn of the camera [px]. */
const CLICK_PX = 4;
const MARKED = new Color(0x1f6feb);
const fileOf = (engine: EngineName, level: Level) => `${import.meta.env.BASE_URL}models/${engine}_exterior${level === 'closeup' ? '' : `_${level}`}.glb`;

const cornersOf = ({ min, max }: Box3): Vector3[] => [min.x, max.x].flatMap((x) => [min.y, max.y].flatMap((y) => [min.z, max.z].map((z) => new Vector3(x, y, z))));

async function loadModel(engine: EngineName, level: Level): Promise<Model> {
  const { scene } = await new GLTFLoader().loadAsync(fileOf(engine, level));
  const meshes: Mesh[] = [];
  let error: unknown;
  scene.traverse((o) => {
    if (o instanceof Mesh) meshes.push(o);
    if (o.userData.level === level) error = o.userData.error_m;
  });
  if (typeof error !== 'number' || !Number.isFinite(error)) throw new Error(`${fileOf(engine, level)}：沒有寫和特寫版差多少`);
  scene.updateMatrixWorld(true);
  return { group: scene, error, parts: meshes.map((mesh) => ({ mesh, label: partLabel(mesh.name, mesh.userData), box: new Box3().setFromObject(mesh) })) };
}

async function loadEngine(engine: EngineName): Promise<Loaded> {
  const models = Object.fromEntries(await Promise.all(LEVELS.map(async (l) => [l, await loadModel(engine, l)] as const))) as Record<Level, Model>;
  const errors = Object.fromEntries(LEVELS.map((l) => [l, models[l].error])) as Record<Level, number>;
  return { engine, models, errors, box: new Box3().setFromObject(models.closeup.group) };
}

function dispose({ models }: Loaded): void {
  for (const { parts } of Object.values(models)) {
    for (const { mesh } of parts) {
      const material = mesh.material as MeshStandardMaterial;
      for (const t of [material.aoMap, material.normalMap]) t?.dispose();
      material.dispose();
      mesh.geometry.dispose();
    }
  }
}

export class EngineScene {
  private readonly renderer: WebGPURenderer;
  private readonly scene = new Scene();
  private readonly camera = new PerspectiveCamera(VERTICAL_DEG, 1, 0.05, 2 * FARTHEST_M);
  private readonly controls: OrbitControls;
  private readonly watcher: ResizeObserver;
  private loaded: Loaded | null = null;
  private shown: Model | null = null;
  private marked: string | null = null;
  private wanted: EngineName | null = null;
  private closed = false;
  private frame = 0;

  private constructor(private readonly canvas: HTMLCanvasElement, private readonly onView: (v: View) => void, private readonly onPick: (name: string | null) => void) {
    this.renderer = new WebGPURenderer({ canvas, antialias: true });
    this.renderer.toneMapping = ACESFilmicToneMapping;
    this.scene.environmentIntensity = LIGHT;
    this.scene.background = new Color(0x1b2027);
    this.controls = new OrbitControls(this.camera, canvas);
    this.controls.minDistance = NEAREST_M;
    this.controls.maxDistance = FARTHEST_M;
    this.controls.addEventListener('change', this.redraw);
    this.watcher = new ResizeObserver(this.resize);
  }

  static async open(canvas: HTMLCanvasElement, onView: (v: View) => void, onPick: (name: string | null) => void): Promise<EngineScene> {
    const s = new EngineScene(canvas, onView, onPick);
    await s.renderer.init();
    const light = new PMREMGenerator(s.renderer);
    s.scene.environment = light.fromScene(new RoomEnvironment()).texture;
    light.dispose();
    s.watcher.observe(canvas);
    canvas.addEventListener('pointerdown', s.press);
    return s;
  }

  /** Load an engine and look at all of it. */
  async show(engine: EngineName): Promise<void> {
    this.wanted = engine;
    const loaded = await loadEngine(engine);
    if (this.closed || this.wanted !== engine) return dispose(loaded);
    if (this.shown) this.scene.remove(this.shown.group);
    if (this.loaded) dispose(this.loaded);
    this.loaded = loaded;
    this.shown = null;
    const size = loaded.box.getSize(new Vector3()).length();
    loaded.box.getCenter(this.controls.target);
    this.camera.position.copy(this.controls.target).add(new Vector3(0.35, 0.2, 1).setLength(1.15 * size));
    this.controls.update();
    this.redraw();
  }

  /** Paint one part, or none, in the marking colour. */
  mark(name: string | null): void {
    this.marked = name;
    this.redraw();
  }

  close(): void {
    this.closed = true;
    cancelAnimationFrame(this.frame);
    this.watcher.disconnect();
    this.canvas.removeEventListener('pointerdown', this.press);
    this.controls.dispose();
    if (this.loaded) dispose(this.loaded);
    this.renderer.dispose();
  }

  private readonly resize = (): void => {
    const { clientWidth: w, clientHeight: h } = this.canvas;
    if (w === 0 || h === 0) return;
    this.renderer.setPixelRatio(window.devicePixelRatio);
    this.renderer.setSize(w, h, false);
    this.camera.aspect = w / h;
    this.camera.updateProjectionMatrix();
    this.redraw();
  };

  private readonly redraw = (): void => {
    if (this.frame === 0 && !this.closed) this.frame = requestAnimationFrame(this.draw);
  };

  private readonly draw = (): void => {
    this.frame = 0;
    const { loaded, camera } = this;
    if (!loaded) return;
    camera.updateMatrixWorld();
    const distance = loaded.box.distanceToPoint(camera.position);
    const corners = cornersOf(loaded.box).map((p) => p.applyMatrix4(camera.matrixWorldInverse).toArray());
    const pixel = pixelSize(distance, camera.fov, this.canvas.height, farthestOff(corners, camera.fov, camera.aspect));
    const level = levelFor(loaded.errors, pixel);
    const model = loaded.models[level];
    if (this.shown !== model) {
      if (this.shown) this.scene.remove(this.shown.group);
      this.scene.add(model.group);
      this.shown = model;
    }
    for (const { mesh } of model.parts) this.paint(mesh);
    const sight = new Frustum().setFromProjectionMatrix(new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse), camera.coordinateSystem);
    this.renderer.render(this.scene, camera);
    const error = loaded.errors[level];
    this.onView({ engine: loaded.engine, level, distance, errorPx: error === 0 ? 0 : error / pixel, parts: model.parts.filter((p) => sight.intersectsBox(p.box)).map((p) => p.label) });
  };

  /** All parts share the material of the file: the marked one gets a copy of it. */
  private paint(mesh: Mesh): void {
    const plain = (mesh.userData.plain ?? mesh.material) as MeshStandardMaterial;
    const mark = mesh.name === this.marked;
    if (mark === (mesh.material !== plain)) return;
    if (mark) {
      const copy = plain.clone();
      copy.emissive = MARKED;
      mesh.userData.plain = plain;
      mesh.material = copy;
    } else {
      (mesh.material as MeshStandardMaterial).dispose();
      mesh.material = plain;
    }
  }

  private readonly press = (down: PointerEvent): void => {
    const up = (e: PointerEvent): void => {
      if (Math.hypot(e.clientX - down.clientX, e.clientY - down.clientY) < CLICK_PX) this.pick(e);
    };
    window.addEventListener('pointerup', up, { once: true });
  };

  private pick(e: PointerEvent): void {
    if (!this.shown) return;
    const r = this.canvas.getBoundingClientRect();
    const ray = new Raycaster();
    ray.setFromCamera(new Vector2(((e.clientX - r.left) / r.width) * 2 - 1, 1 - ((e.clientY - r.top) / r.height) * 2), this.camera);
    this.onPick(ray.intersectObject(this.shown.group, true)[0]?.object.name ?? null);
  }
}
