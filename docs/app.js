// Keep the module and wasm paths relative to the Pages project directory.
const status = document.querySelector('#status');
try {
  const { default: init } = await import('./pkg/thingi10k_native.js');
  await init();
  status.remove();
} catch (error) {
  status.textContent = 'Could not start Thingi10K. Reload the page or try a browser with WebGPU or WebGL 2.';
  console.error(error);
}
