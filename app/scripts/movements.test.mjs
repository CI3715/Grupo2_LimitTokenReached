import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { createRequire } from 'node:module';
import ts from 'typescript';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';

const resolveDependency = createRequire(import.meta.url);

// Usa el compilador ya instalado; no requiere otro runner ni modificar el código productivo.
function load(relative, mocks = {}) {
  const filename = path.resolve(import.meta.dirname, '..', relative);
  const source = ts.transpileModule(fs.readFileSync(filename, 'utf8'), {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2020, jsx: ts.JsxEmit.ReactJSX },
  }).outputText;
  const compiledModule = { exports: {} };
  vm.runInThisContext(`(function(require, module, exports) { ${source}\n})`, { filename })(
    (name) => {
      if (Object.hasOwn(mocks, name)) return mocks[name];
      if (name.endsWith('.css')) return {};
      if (name.startsWith('@/')) {
        const aliasPath = `src/${name.slice(2)}`;
        const candidates = [
          `${aliasPath}.ts`,
          `${aliasPath}.tsx`,
          `${aliasPath}/index.ts`,
          `${aliasPath}/index.tsx`,
        ];
        const resolved = candidates.find((candidate) =>
          fs.existsSync(path.resolve(import.meta.dirname, '..', candidate)),
        );
        if (!resolved) throw new Error(`No se pudo resolver el alias ${name}`);
        return load(resolved, mocks);
      }
      if (name.startsWith('./') || name.startsWith('../')) {
        const importPath = path.resolve(path.dirname(filename), name);
        const candidates = [
          importPath,
          `${importPath}.ts`,
          `${importPath}.tsx`,
          `${importPath}.js`,
          `${importPath}.mjs`,
          path.join(importPath, 'index.ts'),
          path.join(importPath, 'index.tsx'),
        ];
        const resolved = candidates.find((candidate) => fs.existsSync(candidate));
        if (!resolved) throw new Error(`No se pudo resolver el import relativo ${name} desde ${filename}`);
        return load(path.relative(path.resolve(import.meta.dirname, '..'), resolved), mocks);
      }
      return resolveDependency(name);
    }, compiledModule, compiledModule.exports,
  );
  return compiledModule.exports;
}

const request = {
  cuenta_id: 'cuenta-real', tipo: 'Gasto', monto: '50.00', fecha: '2026-10-19',
  categoria_id: 'categoria-real', nota: null,
};
const response = {
  ...request, id: 'movimiento-real', es_correccion: false, movimiento_original_id: null,
};

test('envía el comando y el contrato exactos, preservando el monto como string y nota null', async () => {
  const service = load('src/services/registerMovement.ts', {
    '@tauri-apps/api/core': { invoke: async (command, args) => {
      assert.equal(command, 'registrar_movimiento');
      assert.deepEqual(args, { datos: request });
      assert.equal(typeof args.datos.monto, 'string');
      return response;
    } },
  });
  assert.deepEqual(await service.registerMovement(request), response);
});

test('acepta un monto equivalente normalizado por el backend', async () => {
  const service = load('src/services/registerMovement.ts', {
    '@tauri-apps/api/core': { invoke: async () => ({ ...response, monto: '50' }) },
  });
  assert.equal((await service.registerMovement(request)).monto, '50');
});

for (const [name, patch] of Object.entries({
  'otra cuenta': { cuenta_id: 'otra' },
  'otro monto': { monto: '50.01' },
  'monto numérico': { monto: 50 },
  'otra fecha': { fecha: '2026-10-18' },
  'otra categoría': { categoria_id: 'otra' },
  'ajuste': { tipo: 'Ajuste', es_correccion: true },
  'id ausente': { id: undefined },
  'referencia de corrección': { movimiento_original_id: 'original' },
})) {
  test(`respuesta inesperada (${name}): exige verificar antes de reenviar`, async () => {
    const service = load('src/services/registerMovement.ts', {
      '@tauri-apps/api/core': { invoke: async () => ({ ...response, ...patch }) },
    });
    await assert.rejects(service.registerMovement(request), (error) => error.verificarRegistro === true);
  });
}

test('preserva el campo y mensaje del error de dominio en objeto o JSON', async () => {
  const error = { campo: 'monto', mensaje: 'El monto debe ser mayor que cero' };
  const service = load('src/services/registerMovement.ts', {
    '@tauri-apps/api/core': { invoke: async () => { throw error; } },
  });
  await assert.rejects(service.registerMovement(request), (caught) => caught === error);
  for (const value of [error, JSON.stringify(error)]) {
    assert.equal(service.movementError(value).campo, error.campo);
    assert.equal(service.movementError(value).mensaje, error.mensaje);
  }
  assert.ok(service.movementError(null).mensaje);
  assert.equal(service.movementError('No disponible').mensaje, 'No disponible');
});

test('delega la fecha futura al backend y conserva su error de campo', async () => {
  const futureRequest = { ...request, fecha: '2030-01-01' };
  const error = { campo: 'fecha', mensaje: 'La fecha no puede ser futura' };
  const service = load('src/services/registerMovement.ts', {
    '@tauri-apps/api/core': { invoke: async (command, args) => {
      assert.equal(command, 'registrar_movimiento');
      assert.deepEqual(args, { datos: futureRequest });
      throw error;
    } },
  });
  await assert.rejects(service.registerMovement(futureRequest), (caught) => caught === error);
  for (const value of [error, JSON.stringify(error)]) {
    assert.equal(service.movementError(value).campo, 'fecha');
    assert.equal(service.movementError(value).mensaje, error.mensaje);
  }
});

test('advertencia exacta: igualdad, fracciones, saldo negativo y cantidades superiores a Number.MAX_SAFE_INTEGER', () => {
  const { expenseExceedsBalance: exceeds } = load('src/types/movements.ts');
  assert.equal(exceeds('0.30', '0.3'), false);
  assert.equal(exceeds('0.31', '0.30'), true);
  assert.equal(exceeds('50', '100.00'), false);
  assert.equal(exceeds('0.00000002', '0.00000001'), true);
  assert.equal(exceeds('9007199254740993.01', '9007199254740993.00'), true);
  assert.equal(exceeds('9007199254740993.00', '9007199254740993.01'), false);
  assert.equal(exceeds('1', '-10'), true);
  assert.equal(exceeds('no es un monto', '100'), false);
});

const formProps = {
  account: { id: 'cuenta-real', nombre: 'Mi cuenta', moneda_codigo: 'USD', saldo: '100.00' },
  currency: { codigo: 'USD', nombre: 'Dólar', simbolo: '$', decimales: 2 },
  categories: [
    { id: 'gasto-real', nombre: 'Alimentación', tipo: 'Gasto' },
    { id: 'ingreso-real', nombre: 'Salario', tipo: 'Ingreso' },
  ],
  onRegister: async () => response, onRegistered() {}, onCancel() {},
};

test('formulario inicial: cuenta recibida, solo ingreso/gasto, IDs reales y categorías del tipo seleccionado', () => {
  const { MovementForm } = load('src/components/movements/movement-form.tsx');
  const html = renderToStaticMarkup(React.createElement(MovementForm, formProps));
  assert.match(html, /Mi cuenta/);
  assert.match(html, /Monto \(USD\)/);
  assert.match(html, /value="Gasto"/);
  assert.match(html, /value="Ingreso"/);
  assert.doesNotMatch(html, /value="Ajuste"/);
  assert.match(html, /value="gasto-real"/);
  assert.doesNotMatch(html, /value="ingreso-real"/);
  assert.doesNotMatch(html, /name="cuenta_id"/);
  const amountInput = html.match(/<input\b[^>]*name="monto"[^>]*>/)?.[0] ?? '';
  assert.match(amountInput, /type="text"/);
  assert.match(amountInput, /inputMode="decimal"/);
  const now = new Date();
  const today = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}-${String(now.getDate()).padStart(2, '0')}`;
  const dateInput = html.match(/<input\b[^>]*name="fecha"[^>]*>/)?.[0] ?? '';
  // El dominio rechaza fechas futuras; el formulario presenta el error devuelto.
  assert.match(dateInput, /type="date"/);
  assert.match(dateInput, /aria-describedby="[^"]*-fecha-error"/);
  assert.match(dateInput, new RegExp(`value="${today}"`));
});

test('sin catálogo real muestra estado vacío y deshabilita el registro', () => {
  const { MovementForm } = load('src/components/movements/movement-form.tsx');
  const html = renderToStaticMarkup(React.createElement(MovementForm, { ...formProps, categories: [] }));
  assert.match(html, /No hay categorías de gasto disponibles/);
  assert.match(html, /type="submit"[^>]*disabled/);
});

test('sugerencias: coincidencia exacta prioritaria y excluye categorías archivadas', () => {
  const { suggestCategoryFromHistory } = load('src/features/movements/register-movement.ts', {
    '@/services/budgets': { listBudgetProgress: async () => [] },
    '@/services/registerMovement': { movementError() {}, registerMovement() {} },
  });
  const categories = [
    { id: 'exacta', nombre: 'Alimentación', tipo: 'Gasto', padre_id: null, archivada: false },
    { id: 'palabras', nombre: 'Transporte', tipo: 'Gasto', padre_id: null, archivada: false },
    { id: 'archivada', nombre: 'Servicios', tipo: 'Gasto', padre_id: null, archivada: true },
  ];
  const history = [
    { tipo: 'Gasto', es_correccion: false, nota: 'Compra del mercado', categoria_id: 'exacta', fecha: '2026-10-01' },
    { tipo: 'Gasto', es_correccion: false, nota: 'Compra mercado', categoria_id: 'palabras', fecha: '2026-10-18' },
    { tipo: 'Gasto', es_correccion: false, nota: 'pago mercado', categoria_id: 'archivada', fecha: '2026-10-19' },
  ];

  const result = suggestCategoryFromHistory('Compra del mercado', history, categories);
  assert.equal(result.categoriaId, 'exacta');
  assert.match(result.motivo, /exacta/i);
});

test('sugerencias: desempata por fecha reciente y usa el diccionario de fábrica', () => {
  const { suggestCategoryFromHistory } = load('src/features/movements/register-movement.ts', {
    '@/services/budgets': { listBudgetProgress: async () => [] },
    '@/services/registerMovement': { movementError() {}, registerMovement() {} },
  });
  const categories = [
    { id: 'food', nombre: 'Alimentación', tipo: 'Gasto', padre_id: null, archivada: false },
    { id: 'transport', nombre: 'Transporte', tipo: 'Gasto', padre_id: null, archivada: false },
  ];
  const history = [
    { tipo: 'Gasto', es_correccion: false, nota: 'compra café', categoria_id: 'food', fecha: '2026-10-01' },
    { tipo: 'Gasto', es_correccion: false, nota: 'compra taxi', categoria_id: 'transport', fecha: '2026-10-20' },
  ];
  assert.equal(
    suggestCategoryFromHistory('compra', history, categories).categoriaId,
    'transport',
  );
  const factorySuggestion = suggestCategoryFromHistory('Pagué la gasolina', [], categories);
  assert.equal(factorySuggestion.categoriaId, 'transport');
  assert.match(factorySuggestion.motivo, /fábrica/i);
});

test('aviso de presupuesto se emite solo al cruzar el umbral o el límite', () => {
  const { budgetCrossingWarning } = load('src/features/movements/register-movement.ts', {
    '@/services/budgets': { listBudgetProgress: async () => [] },
    '@/services/registerMovement': { movementError() {}, registerMovement() {} },
  });
  const before = { estado: 'EnOrden', gastado: 50, umbral_porcentaje: 80, porcentaje_gastado: 50 };
  const near = { estado: 'CercaDelLimite', gastado: 80, umbral_porcentaje: 80, porcentaje_gastado: 80 };
  const exceeded = { estado: 'Excedido', gastado: 105, umbral_porcentaje: 80, porcentaje_gastado: 105 };

  assert.match(budgetCrossingWarning(before, near), /umbral/i);
  assert.equal(budgetCrossingWarning(near, near), null);
  assert.match(budgetCrossingWarning(before, exceeded), /superó el límite/i);
});
