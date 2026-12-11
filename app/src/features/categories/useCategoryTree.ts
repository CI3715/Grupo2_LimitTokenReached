"use client";

import { useMemo, useState } from "react";
import {
  buildCategoryTree,
  findDuplicateCategoryIds,
} from "@/features/categories/categoryTreeModel";
import type { CategoriaDTO } from "@/types/movements";

export interface CategoryTreeOptions {
  categories: CategoriaDTO[];
  busy: boolean;
  onRename: (category: CategoriaDTO, newName: string) => Promise<boolean>;
  onArchive: (category: CategoriaDTO) => Promise<void>;
  onUnarchive: (category: CategoriaDTO) => Promise<void>;
  onCheckUsage: (category: CategoriaDTO) => Promise<boolean | null>;
  onDelete: (category: CategoriaDTO) => Promise<void>;
}

interface PendingCategoryAction {
  category: CategoriaDTO;
  action: "archive" | "delete";
  isUsed: boolean;
}

export function useCategoryTree({
  categories,
  busy,
  onRename,
  onArchive,
  onUnarchive,
  onCheckUsage,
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
    setPendingAction({ category, action: "archive", isUsed: false });
  }

  async function requestDelete(category: CategoriaDTO) {
    if (busy) return;
    const isUsed = await onCheckUsage(category);
    if (isUsed === null) return;
    setPendingAction({
      category,
      action: isUsed ? "archive" : "delete",
      isUsed,
    });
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
