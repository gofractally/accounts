// Public subset of PSIO's prepared query reader used by Accounts.
export interface PqlArtifact {
  format: string;
  version: number;
  query: string;
  signature: string;
  keys: string[];
  units: number[];
}
export declare class PqlPrepared<Variables extends object, Data> {
  request(variables: Variables): Uint8Array;
  read(answer: Uint8Array): { data?: Data | null; errors?: { message: string }[] };
  static otherDefinitions(answer: Uint8Array): boolean;
}
export declare function loadPrepared<Variables extends object, Data>(artifact: PqlArtifact): PqlPrepared<Variables, Data>;
