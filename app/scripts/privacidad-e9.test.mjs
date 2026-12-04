import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import vm from 'node:vm';
import ts from 'typescript';

// Esta prueba vigila los servicios frontend aislados; no captura el tráfico
// del proceso Tauri, Git ni servicios externos del sistema operativo.
function cargar(relative, dependencias, red) {
  const filename = path.resolve(import.meta.dirname, '..', relative);
  const source = ts.transpileModule(fs.readFileSync(filename, 'utf8'), {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2020 },
  }).outputText;
  const compiled = { exports: {} };
  const context = vm.createContext({
    module: compiled,
    exports: compiled.exports,
    require: (name) => {
      if (!(name in dependencias)) throw new Error(`Dependencia no prevista: ${name}`);
      return dependencias[name];
    },
    fetch: (...args) => { red.push(args); throw new Error('Red no permitida en esta prueba'); },
    WebSocket: class { constructor(...args) { red.push(args); throw new Error('Red no permitida en esta prueba'); } },
  });
  vm.runInContext(source, context, { filename });
  return compiled.exports;
}

test('categorías y presupuestos se envían a comandos locales y no a fetch', async () => {
  const red = [];
  const comandos = [];
  const invoke = async (nombre, datos) => { comandos.push({ nombre, datos }); return {}; };
  const create = cargar('src/services/createCategory.ts', { '@tauri-apps/api/core': { invoke } }, red);
  const budgets = cargar('src/services/budgets.ts', { '@tauri-apps/api/core': { invoke } }, red);
  const categoria = { nombre: 'Compra sensible de prueba', tipo: 'Gasto', padre_id: null };
  const presupuesto = { categoria_id: 'cat-prueba', limite: 6000000000000, umbral_porcentaje: 80, mes: '2026-11' };
  await create.createCategory(categoria);
  await budgets.defineBudget(presupuesto);
  await budgets.listBudgetProgress('2026-11');
  assert.deepEqual(comandos.map((c) => c.nombre), ['crear_categoria', 'definir_presupuesto', 'consultar_avances_presupuestos']);
  assert.deepEqual(comandos[0].datos.datos, categoria);
  assert.deepEqual(comandos[1].datos.datos, presupuesto);
  assert.equal(red.length, 0);
});

test('la sugerencia usa el historial recibido sin llamar red ni comandos', () => {
  const red = [];
  const comandos = [];
  const modulo = cargar('src/features/movements/register-movement.ts', {
    '@/services/budgets': { listBudgetProgress: () => { comandos.push('presupuestos'); } },
    '@/services/registerMovement': { registerMovement: () => { comandos.push('movimiento'); }, movementError: (error) => error },
  }, red);
  const categorias = [{ id: 'mercado', nombre: 'Mercado', tipo: 'Gasto', padre_id: null, archivada: false }];
  const historial = [{ tipo: 'Gasto', nota: 'mercado privado', categoria_id: 'mercado', fecha: '2026-11-03', es_correccion: false }];
  const sugerencia = modulo.suggestCategoryFromHistory('mercado privado', historial, categorias);
  assert.equal(sugerencia.categoriaId, 'mercado');
  assert.equal(red.length, 0);
  assert.equal(comandos.length, 0);
});
