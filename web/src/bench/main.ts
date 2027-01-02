import { parse } from 'yaml';
import vehicleYaml from '../../../data/vehicle.yaml?raw';
import { lookup } from '../data/audit';
import type { EntryTiming } from './entry.worker';

const doc = parse(vehicleYaml);
// Timing only (C48): the bench output is a cost in µs, never a physical result,
// so unverified engine inputs use their former number (C73 allows this file).
const v = (path: string) => {
  const p = lookup(doc, path) as { value: number | null; placeholder?: number };
  return p.value ?? (p.placeholder as number);
};
const l1 = (k: string) => v(`raptor.raptor3.l1.${k}`);
const r = v('raptor.raptor3.l1.throat_radius');
const params = [
  Math.PI * r * r, v('raptor.raptor3.l1.nozzle_area_ratio'), l1('chamber_pressure_100'), v('raptor.family.mixture_ratio'),
  v('raptor.raptor3.l1.cstar_efficiency'), l1('cf_efficiency'), v('raptor.family.film_fraction_2019'), l1('opb_mixture_ratio'),
  l1('fpb_mixture_ratio'), l1('eta_pump_ox'), l1('eta_pump_fuel'), l1('eta_turbine_ox'), l1('eta_turbine_fuel'),
  l1('k_main_injector'), l1('k_preburner_injector'), l1('k_cooling_jacket'), l1('pump_inlet_ox'), l1('pump_inlet_fuel'),
];
/** `bench.html?entry` flies the guided entry instead (C136), which takes a minute. */
function timeEntry() {
  const w = new Worker(new URL('./entry.worker.ts', import.meta.url), { type: 'module' });
  const show = (text: string) => {
    document.querySelector('[data-testid="entry-timing"]')!.textContent = text;
  };
  w.onmessage = (ev: MessageEvent<EntryTiming>) => show(JSON.stringify(ev.data));
  w.onerror = (ev) => show(`error: ${ev.message}`);
  w.postMessage(null);
}

function timeSteps() {
  const w = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' });
  w.onmessage = (ev: MessageEvent<{ poweredUs: number; coastFactor: number }>) => {
    document.querySelector('[data-testid="powered-us"]')!.textContent = ev.data.poweredUs.toFixed(2);
    document.querySelector('[data-testid="coast-factor"]')!.textContent = ev.data.coastFactor.toFixed(0);
  };
  w.postMessage({ params });
}

if (new URLSearchParams(location.search).has('entry')) timeEntry();
else timeSteps();
