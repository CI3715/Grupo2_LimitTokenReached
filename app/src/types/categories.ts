import type { CreateCategoryFormValues } from "./schemas";

export type CrearCategoriaRequest = CreateCategoryFormValues;

export interface RenombrarCategoriaRequest {
  categoria_id: string;
  nuevo_nombre: string;
}

export interface ArchivarCategoriaRequest {
  categoria_id: string;
}

export interface EliminarCategoriaRequest {
  categoria_id: string;
}
