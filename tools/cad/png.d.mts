export interface Picture { width: number; height: number; channels: number; data: Uint8Array }
export function readPng(bytes: Uint8Array): Picture;
export function pictureDifferences(a: Picture, b: Picture, rays: boolean): string[];
