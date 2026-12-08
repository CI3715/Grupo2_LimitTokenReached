"use client";

import { BudgetNotice } from "@/components/presupuesto/BudgetNotice";
import { BudgetAccountHeader } from "@/components/presupuesto/BudgetAccountHeader";
import { BudgetForm } from "@/components/presupuesto/BudgetForm";
import { BudgetListSection } from "@/components/presupuesto/BudgetListSection";
import { BudgetReportSection } from "@/components/presupuesto/BudgetReportSection";
import { BudgetTabs } from "@/components/presupuesto/BudgetTabs";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { useBudgetWorkspace } from "@/features/budgets/useBudgetWorkspace";
import "../informes/informes.css";
import "./presupuestos.css";

export default function PresupuestosPage() {
  const {
    usuario,
    perfilLocalId,
    authCargando,
    month,
    onMonthChange,
    reportFrom,
    setReportFrom,
    reportTo,
    setReportTo,
    view,
    setView,
    categories,
    accounts,
    currencies,
    baseCurrency,
    budgets,
    progressByCategory,
    report,
    reportProfileId,
    reportCategoryId,
    setReportCategoryId,
    categoryId,
    setCategoryId,
    limit,
    setLimit,
    threshold,
    setThreshold,
    accountId,
    setAccountId,
    busy,
    loading,
    error,
    notice,
    categoriesForExpense,
    handleDefineBudget,
    handleDeleteBudget,
    dataIsCurrent,
    amountFromScaled,
    statusLabel,
    categoryDisplayName,
  } = useBudgetWorkspace();

  return (
    <div className="accounts-page budgets-page">
      <div className="accounts-shell">
        <AccountsSidebar
          active="presupuestos"
          sesionActiva={Boolean(usuario)}
          modoLocal={!usuario && Boolean(perfilLocalId)}
        />
        <main className="accounts-workspace">
          <BudgetAccountHeader
            month={month}
            onMonthChange={onMonthChange}
          />
          <BudgetTabs setView={setView} view={view}/>
          <BudgetNotice
            authCargando={authCargando}
            dataIsCurrent={dataIsCurrent}
            error={error}
            loading={loading}
            notice={notice}
            perfilLocalId={perfilLocalId}
          />
          {!loading && dataIsCurrent && view === "budgets" && (
            <div className="budgets-layout">
              <BudgetForm
                baseCurrency={baseCurrency}
                busy={busy}
                categories={categories}
                categoriesForExpense={categoriesForExpense}
                categoryId={categoryId}
                handleDefineBudget={handleDefineBudget}
                limit={limit}
                setCategoryId={setCategoryId}
                setLimit={setLimit}
                setThreshold={setThreshold}
                threshold={threshold}
              />

              <BudgetListSection
                amountFromScaled={amountFromScaled}
                budgets={budgets}
                busy={busy}
                categories={categories}
                categoryDisplayName={categoryDisplayName}
                currencies={currencies}
                handleDeleteBudget={handleDeleteBudget}
                month={month}
                progressByCategory={progressByCategory}
                statusLabel={statusLabel}
              />
            </div>
          )}

          {!loading && dataIsCurrent && view === "report" && (
            <BudgetReportSection
              accountId={accountId}
              accounts={accounts}
              amountFromScaled={amountFromScaled}
              currencies={currencies}
              perfilLocalId={perfilLocalId}
              report={report}
              reportCategoryId={reportCategoryId}
              reportFrom={reportFrom}
              reportProfileId={reportProfileId}
              reportTo={reportTo}
              setAccountId={setAccountId}
              setReportCategoryId={setReportCategoryId}
              setReportFrom={setReportFrom}
              setReportTo={setReportTo}
              statusLabel={statusLabel}
            />
)}
        </main>
      </div>
    </div>
  );
}
