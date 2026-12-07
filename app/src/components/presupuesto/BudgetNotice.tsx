interface BudgetNoticeProps{
    notice: string; 
    error: string; 
    authCargando: boolean;
    loading: boolean; 
    perfilLocalId: string | null;
    dataIsCurrent: boolean;
}

export function BudgetNotice(
    {
        notice, 
        error,
        loading, 
        authCargando, 
        perfilLocalId,
        dataIsCurrent,
    }: BudgetNoticeProps
){
    return (

        <>
            {notice && <p className="budgets-notice" role="status">{notice}</p>}
            {error && <p className="budgets-error" role="alert">{error}</p>}
            {(authCargando || loading || (perfilLocalId && !dataIsCurrent)) && (
            <p className="accounts-feedback">Cargando datos locales…</p>
            )}
            {!authCargando && !perfilLocalId && (
            <p className="accounts-feedback" role="status">
                No hay un perfil local activo para consultar estos datos.
            </p>
            )}
        </>

    )
}