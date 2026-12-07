interface HeritageWarningProps{
    missingRateLabels: string[];
}

export function HeritageWarning({missingRateLabels}: HeritageWarningProps){
    return (
        <div className="patrimonio-warning" role="status">
            No se puede mostrar el total consolidado, faltan las tasas:{" "}
            {missingRateLabels.join(", ")}.
        </div>
    )
}