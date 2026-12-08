import { normalizeName } from "@/types/categories";
import type { CategoriaDTO } from "@/types/movements";

export interface CategoryTreeNode {
  category: CategoriaDTO;
  children: CategoryTreeNode[];
}

export function buildCategoryTree(
  categories: CategoriaDTO[],
  showArchived: boolean,
): CategoryTreeNode[] {
  const childrenByParent = new Map<string, CategoriaDTO[]>();
  for (const category of categories) {
    if (!category.padre_id) continue;
    const siblings = childrenByParent.get(category.padre_id) ?? [];
    siblings.push(category);
    childrenByParent.set(category.padre_id, siblings);
  }

  function buildNode(category: CategoriaDTO): CategoryTreeNode | null {
    const children = (childrenByParent.get(category.id) ?? [])
      .filter((child) => showArchived || !child.archivada)
      .map(buildNode)
      .filter((child): child is CategoryTreeNode => child !== null);

    if (!showArchived && category.archivada && children.length === 0) {
      return null;
    }

    return { category, children };
  }

  return categories
    .filter(
      (category) =>
        !category.padre_id &&
        (showArchived ||
          !category.archivada ||
          (childrenByParent.get(category.id) ?? []).some(
            (child) => !child.archivada,
          )),
    )
    .map(buildNode)
    .filter((node): node is CategoryTreeNode => node !== null);
}

export function findDuplicateCategoryIds(
  categories: CategoriaDTO[],
): ReadonlySet<string> {
  const firstByName = new Map<string, string>();
  const duplicates = new Set<string>();

  for (const category of categories) {
    const key = JSON.stringify([
      category.tipo,
      category.padre_id,
      normalizeName(category.nombre),
    ]);
    const firstId = firstByName.get(key);
    if (firstId) {
      duplicates.add(firstId);
      duplicates.add(category.id);
    } else {
      firstByName.set(key, category.id);
    }
  }

  return duplicates;
}

export function findCategoryIdsWithChildren(
  categories: CategoriaDTO[],
): ReadonlySet<string> {
  return new Set(
    categories.flatMap((category) =>
      category.padre_id ? [category.padre_id] : [],
    ),
  );
}
