import {Button} from "@/components/global/buttons/Button";

interface CategoriesFooterProps {
    busy: boolean;
    isArchive: boolean;
    onCancel: () => void;
    onConfirm: () => void;
}

function CategoriesFooter({ busy, isArchive, onCancel, onConfirm }: CategoriesFooterProps){
    return(
        <footer>
            <Button disabled={busy} onClick={onCancel}>Cancelar</Button> 
                <Button disabled={busy} onClick={onConfirm}>
                    {busy
                    ? isArchive
                      ? "Archivando…"
                      : "Eliminando…"
                    : isArchive
                      ? "Archivar"
                      : "Eliminar"}
                </Button>
        </footer>
    )
}

export {CategoriesFooter}