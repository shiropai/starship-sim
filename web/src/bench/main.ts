import { parse } from 'yaml';
import vehicleYaml from '../../../data/vehicle.yaml?raw';
import { lookup } from '../data/audit';

const doc = parse(vehicleYaml);
// Timing only (C48): the bench output is a cost in µs, never a physical result,
// so unverified engine inputs use their former number (C73 allows this file).
const v = (path: string) => {
  const p = lookup(doc, path) as { value: number | null; placeholder?: number };
  return p.value ?? (p.placeholder as number);
};
const l1 = (k: string) => v(`raptor.raptor3.l1.${k}`);
const r = v('raptor.family.throat_radius_2019');
const params = [
  Math.PI * r * r, v('raptor.family.nozzle_area_ratio_booster'), l1('chamber_pressure_100'), v('raptor.family.mixture_ratio'),
  v('raptor.family.cstar_efficiency_2019'), l1('cf_efficiency'), v('raptor.family.film_fraction_2019'), l1('opb_mixture_ratio'),
  l1('fpb_mixture_ratio'), l1('eta_pump_ox'), l1('eta_pump_fuel'), l1('eta_turbine_ox'), l1('eta_turbine_fuel'),
  l1('k_main_injector'), l1('k_preburner_injector'), l1('k_cooling_jacket'), l1('pump_inlet_ox'), l1('pump_inlet_fuel'),
];
const w = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' });
w.onmessage = (ev: MessageEvent<{ poweredUs: number; coastFactor: number }>) => {
  document.querySelector('[data-testid="powered-us"]')!.textContent = ev.data.poweredUs.toFixed(2);
  document.querySelector('[data-testid="coast-factor"]')!.textContent = ev.data.coastFactor.toFixed(0);
};
w.postMessage({ params });
