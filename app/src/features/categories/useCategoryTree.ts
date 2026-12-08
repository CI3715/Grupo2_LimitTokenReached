"use client";

import { useMemo, useState } from "react";
import {
  buildCategoryTree,
  findCategoryIdsWithChildren,
  findDuplicateCategoryIds,
} from "@/features/categories/categoryTreeModel";
import type { CategoriaDTO } from "@/types/movements";

export interface CategoryTreeOptions {
  categories: CategoriaDTO[];
  busy: boolean;
  onRename: (category: CategoriaDTO, newName: string) => Promise<boolean>;
  onArchive: (category: CategoriaDTO) => Promise<void>;
  onUnarchive: (category: CategoriaDTO) => Promise<void>;
  onDelete: (category: CategoriaDTO) => Promise<void>;
}

interface PendingCategoryAction {
  category: CategoriaDTO;
  action: "archive" | "delete";
}

export function useCategoryTree({
  categories,
  busy,
  onRename,
  onArchive,
  onUnarchive,
  onDelete,
}: CategoryTreeOptions) {
  const [showArchived, setShowArchived] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingName, setEditingName] = useState("");
  const [pendingAction, setPendingAction] =
    useState<PendingCategoryAction | null>(null);

  const visibleRoots = useMemo(
    () => buildCategoryTree(categories, showArchived),
    [categories, showArchived],
  );
  const duplicateIds = useMemo(
    () => findDuplicateCategoryIds(categories),
    [categories],
  );
  const categoryIdsWithChildren = useMemo(
    () => findCategoryIdsWithChildren(categories),
    [categories],
  );

  function startRename(category: CategoriaDTO) {
    if (busy) return;
    setEditingId(category.id);
    setEditingName(category.nombre);
  }

  function cancelRename() {
    setEditingId(null);
  }

  async function submitRename(category: CategoriaDTO) {
    if (busy || !editingName.trim()) return;
    const renamed = await onRename(category, editingName);
    if (renamed) {
      setEditingId(null);
      setEditingName("");
    }
  }

  function requestArchive(category: CategoriaDTO) {
    if (busy) return;
    setPendingAction({ category, action: "archive" });
  }

  function requestDelete(category: CategoriaDTO) {
    if (busy || categoryIdsWithChildren.has(category.id)) return;
    setPendingAction({ category, action: "delete" });
  }

  async function confirmPendingAction() {
    if (!pendingAction || busy) return;
    if (pendingAction.action === "archive") {
      await onArchive(pendingAction.category);
    } else {
      await onDelete(pendingAction.category);
    }
    setPendingAction(null);
  }

  function unarchive(category: CategoriaDTO) {
    if (!busy) void onUnarchive(category);
  }

  return {
    showArchived,
    setShowArchived,
    visibleRoots,
    duplicateIds,
    categoryIdsWithChildren,
    editingId,
    editingName,
    setEditingName,
    pendingAction,
    startRename,
    cancelRename,
    submitRename,
    requestArchive,
    requestDelete,
    confirmPendingAction,
    cancelPendingAction: () => setPendingAction(null),
    unarchive,
  };
}
