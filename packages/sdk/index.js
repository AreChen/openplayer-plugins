export function defineOpenPlayerPlugin(setup) {
  if (!globalThis.openplayer) {
    throw new Error("OpenPlayer plugin runtime is not available");
  }
  setup(globalThis.openplayer);
}
