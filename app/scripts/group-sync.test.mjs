import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import vm from 'node:vm';
import { createRequire } from 'node:module';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import ts from 'typescript';

const resolveDependency = createRequire(import.meta.url);

const filename = path.resolve(
  import.meta.dirname,
  '../src/components/social/GroupDetail.tsx',
);
const source = ts.transpileModule(fs.readFileSync(filename, 'utf8'), {
  compilerOptions: {
    module: ts.ModuleKind.CommonJS,
    target: ts.ScriptTarget.ES2020,
    jsx: ts.JsxEmit.ReactJSX,
  },
}).outputText;

const compiled = { exports: {} };
vm.runInThisContext(`(function(require,module,exports){${source}\n})`, {
  filename,
})((name) => {
  if (name === 'react/jsx-runtime') return resolveDependency(name);
  if (name === '@/components/social/GroupForms') {
    return {
      GroupExpenseForm: ({ feedback }) =>
        feedback ? React.createElement(
          'p',
          { className: 'group-success', role: 'status' },
          feedback,
        ) : null,
      InviteMemberForm: () => null,
    };
  }
  return resolveDependency(name);
}, compiled, compiled.exports);

const { GroupDetail } = compiled.exports;

function syncProps(overrides = {}) {
  return {
    cuentas: [
      {
        id: 'available',
        nombre: 'Disponible',
        moneda_codigo: 'USD',
        activa: true,
      },
      {
        id: 'inactive',
        nombre: 'Inactiva',
        moneda_codigo: 'USD',
        activa: false,
      },
      {
        id: 'other-currency',
        nombre: 'Otra moneda',
        moneda_codigo: 'VES',
        activa: true,
      },
    ],
    seleccion: '',
    categorias: [
      {
        id: '00000000-0000-0000-0000-000000000007',
        nombre: 'Otros gastos',
        tipo: 'Gasto',
        padre_id: null,
        archivada: false,
        creada_en: '2026-01-01T00:00:00Z',
      },
    ],
    categoriaSeleccionada: '00000000-0000-0000-0000-000000000007',
    cargandoCategorias: false,
    estado: {
      cursor: 0,
      ultima_sincronizacion: null,
      sesion_vencida: false,
    },
    guardando: false,
    sincronizando: false,
    error: '',
    vincular: async () => true,
    cambiarCategoria: async () => true,
    sincronizar: async () => true,
    ...overrides,
  };
}

function detalleProps(sync) {
  return {
    detalle: {
      id: 'group-1',
      nombre: 'Viaje',
      descripcion: null,
      moneda: 'USD',
      actividad: null,
      miembros: [],
      gastos: [],
      balances: {},
      partes: [],
    },
    usuarioActual: 'carlos',
    amigos: [],
    pending: false,
    gastoFeedback: '',
    sync,
    onInvite: async () => true,
    onRegisterExpense: async () => true,
    onPreview: async () => [],
  };
}

test('selector muestra solo cuentas activas de la moneda del grupo', () => {
  const html = renderToStaticMarkup(
    React.createElement(GroupDetail, detalleProps(syncProps())),
  );

  assert.match(html, /Disponible/);
  assert.doesNotMatch(html, /Inactiva|Otra moneda/);
});

test('selector de categoría muestra Otros gastos como predeterminada', () => {
  const html = renderToStaticMarkup(
    React.createElement(GroupDetail, detalleProps(syncProps())),
  );

  assert.match(html, /Categoría para nuevos gastos recibidos/);
  assert.match(html, /Otros gastos/);
  assert.match(html, /Se aplicará a las partes que se descarguen desde ahora/);
});

test('selector muestra subcategorías con el nombre de su padre', () => {
  const categoriaPadre = {
    id: 'category-parent',
    nombre: 'Alimentación',
    tipo: 'Gasto',
    padre_id: null,
    archivada: false,
    creada_en: '2026-01-01T00:00:00Z',
  };
  const categoriaHija = {
    id: 'category-child',
    nombre: 'Mercado',
    tipo: 'Gasto',
    padre_id: 'category-parent',
    archivada: false,
    creada_en: '2026-01-01T00:00:00Z',
  };
  const html = renderToStaticMarkup(
    React.createElement(
      GroupDetail,
      detalleProps(
        syncProps({
          categorias: [categoriaPadre, categoriaHija],
          categoriaSeleccionada: 'category-child',
        }),
      ),
    ),
  );

  assert.match(html, /Alimentación › Mercado/);
});

test('sesión vencida desactiva sincronización y muestra mensaje', () => {
  const sync = syncProps({
    seleccion: 'available',
    estado: {
      cursor: 0,
      ultima_sincronizacion: null,
      sesion_vencida: true,
    },
  });
  const html = renderToStaticMarkup(
    React.createElement(GroupDetail, detalleProps(sync)),
  );

  assert.match(html, /Tu sesión venció/);
  assert.match(html, /disabled/);
});

test('muestra la última sincronización cuando existe', () => {
  const sync = syncProps({
    seleccion: 'available',
    estado: {
      cursor: 1,
      ultima_sincronizacion: '2026-11-23T17:30:00Z',
      sesion_vencida: false,
    },
  });
  const html = renderToStaticMarkup(
    React.createElement(GroupDetail, detalleProps(sync)),
  );

  assert.match(html, /Última sincronización:/);
  assert.doesNotMatch(html, /Tu sesión venció/);
});

test('aviso de gasto en cola aparece junto al formulario como éxito', () => {
  const props = detalleProps(syncProps());
  props.gastoFeedback = 'Gasto guardado pendiente de envío.';
  const html = renderToStaticMarkup(
    React.createElement(GroupDetail, props),
  );

  assert.match(html, /Gasto guardado pendiente de envío\./);
  assert.match(html, /class="group-success"/);
  assert.doesNotMatch(html, /class="group-page-error"/);
});
