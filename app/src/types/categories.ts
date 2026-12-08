import type { CreateCategoryFormValues } from "./schemas";

export type CrearCategoriaRequest = CreateCategoryFormValues;

export interface RenombrarCategoriaRequest {
  categoria_id: string;
  nuevo_nombre: string;
}

export interface ArchivarCategoriaRequest {
  categoria_id: string;
}

export interface DesarchivarCategoriaRequest {
  categoria_id: string;
}

export interface EliminarCategoriaRequest {
  categoria_id: string;
}

//funciones utiles en la pestana de categorias, que no son componentes: 
export function normalizeName(name: string) {
  return name.trim().normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLocaleLowerCase();
}

export function errorText(error: unknown) {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  if (error && typeof error === "object" && "mensaje" in error && typeof error.mensaje === "string") {
    return error.mensaje;
  }
  return "Ocurrió un error inesperado.";
}

