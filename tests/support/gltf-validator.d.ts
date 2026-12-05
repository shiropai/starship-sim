// Minimal types for the Khronos glTF validator (used by C63).
declare module 'gltf-validator' {
  interface Report {
    validatorVersion: string;
    issues: { numErrors: number; numWarnings: number };
  }
  const validator: { validateBytes(data: Uint8Array): Promise<Report>; version(): string };
  export default validator;
}
