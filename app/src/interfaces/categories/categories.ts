import { CategoriaDTO } from "@/types/movements";

interface CategoryActionDialogProps{
    category: CategoriaDTO;
    action: "archive"|"delete";
    isUsed: boolean;
    busy: boolean;
    onCancel: () => void;
    onConfirm: () => Promise<void>;
}

export type { CategoryActionDialogProps };