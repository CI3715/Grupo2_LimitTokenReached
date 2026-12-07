"use client";

import { Button } from "@/components/global/buttons/Button";
import { useState } from "react";
import type { CrearCategoriaRequest } from "@/types/categories";
import type { CategoriaDTO, TipoCategoriaDTO } from "@/types/movements";

interface CategoryCreateFormProps {
  categories: CategoriaDTO[];
  busy: boolean;
  onCreate: (request: CrearCategoriaRequest) => Promise<boolean>;
}

export function CategoryCreateForm({
  categories,
  busy,
  onCreate,
}: CategoryCreateFormProps) {
  const [name, setName] = useState("");
  const [type, setType] = useState<TipoCategoriaDTO>("Gasto");
  const [parentId, setParentId] = useState("");

  const activeParents = categories.filter(
    (category) =>
      !category.padre_id &&
      !category.archivada &&
      category.tipo === type,
  );

  async function handleSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy || !name.trim()) return;

    const created = await onCreate({
      nombre: name.trim(),
      tipo: type,
      padre_id: parentId || null,
    });
    if (created) {
      setName("");
      setParentId("");
    }
  }

  return (
    <form className="category-create-form" onSubmit={(event) => void handleSubmit(event)}>
      <h2>Crear categoría</h2>
      <label>
        Nombre
        <input
          value={name}
          onChange={(event) => setName(event.target.value)}
          maxLength={80}
          required
          placeholder="Ej. Transporte"
        />
      </label>
      <label>
        Tipo
        <select
          value={type}
          onChange={(event) => {
            setType(event.target.value as TipoCategoriaDTO);
            setParentId("");
          }}
        >
          <option value="Gasto">Gasto</option>
          <option value="Ingreso">Ingreso</option>
        </select>
      </label>
      <label>
        Categoría padre (opcional)
        <select
          value={parentId}
          onChange={(event) => setParentId(event.target.value)}
        >
          <option value="">Sin categoría padre</option>
          {activeParents.map((parent) => (
            <option key={parent.id} value={parent.id}>
              {parent.nombre}
            </option>
          ))}
        </select>
      </label>
      <Button
        className="account-primary"
        type="submit"
        disabled={busy || !name.trim()}
        >
        {busy
          ? "Guardando…"
          : parentId
            ? "Crear subcategoría"
            : "Crear categoría"}
      </Button>
      {parentId && <small>Las subcategorías no pueden tener categorías hijas.</small>}
    </form>
  );
}
