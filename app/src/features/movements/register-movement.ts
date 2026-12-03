import { listBudgetProgress } from "@/services/budgets";
import { movementError, registerMovement } from "@/services/registerMovement";
import type {
  CategoriaDTO,
  MovimientoDTO,
  MovementCategorySuggestion,
} from "@/types/movements";
import type { ReporteAvance } from "@/types/budgets";
import type { RegisterMovementFormValues } from "@/types/schemas";

export async function registerMovementFromForm(
  request: RegisterMovementFormValues,
): Promise<MovimientoDTO> {
  try {
    return await registerMovement(request);
  } catch (error: unknown) {
    throw movementError(error);
  }
}

export function suggestCategoryFromHistory(
  note: string,
  history: MovimientoDTO[],
  categories: CategoriaDTO[],
): MovementCategorySuggestion | null {
  const normalize = (value: string) =>
    value
      .toLocaleLowerCase()
      .normalize("NFD")
      .replace(/[\u0300-\u036f]/g, "")
      .replace(/[^\p{L}\p{N}]+/gu, " ")
      .trim();
  const stopWords = new Set([
    "con", "del", "las", "los", "una", "uno", "por", "para", "que",
    "como", "desde", "este", "esta", "mis", "sus", "sin", "sobre",
  ]);
  const words = (value: string) =>
    new Set(normalize(value).split(/\s+/u).filter((word) => word.length >= 3 && !stopWords.has(word)));
  const normalizedNote = normalize(note);
  const noteWords = words(note);
  if (!noteWords.size) return null;

  const activeExpenseCategories = categories.filter(
    (category) => category.tipo === "Gasto" && !category.archivada,
  );
  const categoryFor = (id: string) =>
    activeExpenseCategories.find((category) => category.id === id);
  const validHistory = history
    .filter((movement) =>
      movement.tipo === "Gasto" &&
      !movement.es_correccion &&
      movement.nota &&
      movement.categoria_id &&
      categoryFor(movement.categoria_id),
    )
    .sort((left, right) =>
      right.fecha.localeCompare(left.fecha) ||
      (left.categoria_id ?? "").localeCompare(right.categoria_id ?? ""),
    );

  const exactMatch = validHistory.find(
    (movement) => normalize(movement.nota ?? "") === normalizedNote,
  );
  if (exactMatch?.categoria_id) {
    const category = categoryFor(exactMatch.categoria_id);
    if (category) {
      return {
        categoriaId: category.id,
        categoriaNombre: categoryLabel(category, categories),
        nota: note,
        motivo: "Coincidencia exacta con una nota de gasto anterior.",
      };
    }
  }

  const scored = validHistory
    .map((movement) => {
      const overlap = [...noteWords].filter((word) => words(movement.nota ?? "").has(word)).length;
      return { movement, overlap };
    })
    .filter((item) => item.overlap > 0)
    .sort((left, right) =>
      right.overlap - left.overlap ||
      right.movement.fecha.localeCompare(left.movement.fecha) ||
      (left.movement.categoria_id ?? "").localeCompare(right.movement.categoria_id ?? ""),
    );
  const best = scored[0];
  if (best?.movement.categoria_id) {
    const category = categoryFor(best.movement.categoria_id);
    if (category) {
      return {
        categoriaId: category.id,
        categoriaNombre: categoryLabel(category, categories),
        nota: note,
        motivo: `Coincide con ${best.overlap} palabra${best.overlap === 1 ? "" : "s"} significativa${best.overlap === 1 ? "" : "s"} de un gasto anterior.`,
      };
    }
  }

  const factoryDictionary: Record<string, string[]> = {
    "alimentacion": ["comida", "mercado", "supermercado", "almuerzo", "cena", "desayuno", "restaurante", "alimento"],
    "transporte": ["taxi", "autobus", "bus", "metro", "gasolina", "combustible", "estacionamiento", "pasaje"],
    "servicios": ["electricidad", "agua", "internet", "telefono", "gas", "factura", "servicio"],
    "salud": ["farmacia", "medicina", "medico", "consulta", "clinica", "hospital", "salud"],
    "educacion": ["colegio", "universidad", "curso", "libro", "matricula", "educacion"],
    "entretenimiento": ["cine", "concierto", "juego", "suscripcion", "viaje", "entretenimiento"],
    "otros gastos": [],
  };
  const factoryMatches = activeExpenseCategories
    .map((category) => {
      const keywords = factoryDictionary[normalize(category.nombre)] ?? [];
      const overlap = [...noteWords].filter((word) => keywords.includes(word)).length;
      return { category, overlap };
    })
    .filter((item) => item.overlap > 0)
    .sort((left, right) =>
      right.overlap - left.overlap ||
      normalize(left.category.nombre).localeCompare(normalize(right.category.nombre)) ||
      left.category.id.localeCompare(right.category.id),
    );
  const factoryMatch = factoryMatches[0];
  return factoryMatch
    ? {
        categoriaId: factoryMatch.category.id,
        categoriaNombre: categoryLabel(factoryMatch.category, categories),
        nota: note,
        motivo: "Sugerencia basada en palabras clave de las categorías de fábrica.",
      }
    : null;
}

function categoryLabel(category: CategoriaDTO, categories: CategoriaDTO[]) {
  const parent = category.padre_id
    ? categories.find((item) => item.id === category.padre_id)
    : undefined;
  return parent ? `${parent.nombre} › ${category.nombre}` : category.nombre;
}

export async function getBudgetProgressForCategory(
  date: string,
  categoryId: string,
): Promise<ReporteAvance | null> {
  const progress = await listBudgetProgress(date.slice(0, 7));
  return progress.find((item) => item.categoria_id === categoryId) ?? null;
}

export function budgetCrossingWarning(
  before: ReporteAvance | null,
  after: ReporteAvance | null,
): string | null {
  if (!after) return null;
  if (after.gastado === null) {
    return "Gasto guardado. No se pudo calcular el avance porque falta una tasa histórica.";
  }
  const crossedThreshold =
    before?.estado === "EnOrden" && after.estado === "CercaDelLimite";
  const crossedLimit =
    before?.estado !== "Excedido" && after.estado === "Excedido";
  if (crossedLimit) {
    return `Gasto guardado. Se superó el límite del presupuesto${after.porcentaje_gastado === null ? "" : ` (${after.porcentaje_gastado.toFixed(1)}%)`}.`;
  }
  if (crossedThreshold) {
    return `Gasto guardado. Se alcanzó el umbral de aviso (${after.umbral_porcentaje}%).`;
  }
  return null;
}
