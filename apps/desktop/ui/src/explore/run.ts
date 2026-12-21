/** The Explore tools all go through one command; tabs get `run` as a prop so
 *  the gallery can answer from saved results. */
import { call } from '../world/bridge';

// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type Run = (tool: string, input?: Record<string, unknown>) => Promise<any>;

export const live: Run = async (tool, input = {}) => {
  const r = await call('explore', { tool, input });
  if (r === null) throw new Error('Explore tools need the app');
  return r;
};

export { num, lerp } from '../vehicles/fmt';
