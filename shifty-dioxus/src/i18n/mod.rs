pub mod cs;
pub mod de;
pub mod en;
// reason: i18n module holds the I18n type; historic naming re-exported below via pub use
#[allow(clippy::module_inception)]
pub mod i18n;

use std::rc::Rc;

pub use i18n::I18n;
use time::macros::format_description;

use crate::{error::ShiftyError, state::week::Week};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    En,
    De,
    Cs,
}
impl Locale {
    pub fn from_str(locale: &str) -> Self {
        match locale {
            "en" => Locale::En,
            "de" => Locale::De,
            "cs" => Locale::Cs,
            _ => Locale::En,
        }
    }
}

pub trait LocaleDef {
    fn format_date(&self, date: &time::Date) -> Rc<str>;
    fn format_week(&self, week: &Week) -> Result<Rc<str>, ShiftyError>;
}
impl LocaleDef for Locale {
    fn format_date(&self, date: &time::Date) -> Rc<str> {
        let formatter = match self {
            Locale::En => format_description!("[year]-[month]-[day]"),
            Locale::De => format_description!("[day].[month].[year]"),
            Locale::Cs => format_description!("[day]. [month]. [year]"),
        };
        date.format(formatter).unwrap_or(date.to_string()).into()
    }
    fn format_week(&self, week: &Week) -> Result<Rc<str>, ShiftyError> {
        Ok(format!(
            "#{}: {} - {}",
            week.week,
            self.format_date(&week.monday()?),
            self.format_date(&week.sunday()?)
        )
        .into())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    Home,
    About,

    // Weekdays
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,

    // Top bar
    Shiftplan,
    Employees,
    MyTime,
    YearOverview,
    Logout,
    TopBarYouAreLabel,
    TopBarAdminGroupLabel,

    // Shiftplan
    ShiftplanCalendarWeek,
    ShiftplanEditAs,
    ShiftplanYouAre,
    ConflictBookingsHeader,
    PersonalCalendarExport,
    /// Phase 49 (PDF-03/PDF-04): download-button label next to the iCal button
    /// in the Shiftplan toolbar. Localised as "PDF" in all three locales
    /// (de/en/cs) — symmetric to the "iCal" shorthand.
    PdfDownload,
    UnsufficientlyBookedCalendarExport,
    WeekMessage,
    ShiftplanFilledOfNeed,
    ShiftplanLastWeek,
    ShiftplanCellAddTitle,
    ShiftplanCellRemoveTitle,
    ShiftplanCreateTitle,
    ShiftplanEditTitle,
    ShiftplanDeleteConfirmTitle,
    ShiftplanDeleteConfirmBody,
    ShiftplanIsPlanningLabel,

    // Booking log
    BookingLogTitle,
    BookingLogShow,
    BookingLogHide,
    BookingLogLoading,
    BookingLogDay,
    BookingLogName,
    BookingLogTime,
    BookingLogCreated,
    BookingLogCreatedBy,
    BookingLogDeleted,
    BookingLogDeletedBy,
    BookingLogFilterName,
    BookingLogFilterDay,
    BookingLogFilterStatus,
    BookingLogFilterCreatedBy,
    BookingLogFilterClear,
    BookingLogFilterAll,
    BookingLogFilterActiveOnly,
    BookingLogFilterDeletedOnly,
    BookingLogDeletedTag,
    BookingNoInfo,

    // Weekly overview page
    WeeklyOverviewTitle,
    PaidVolunteer,
    PaidCommittedVolunteer,
    Committed,
    AvailableRequiredHours,
    MissingHours,
    UnsavedChanges,

    // Employee report
    OverallHeading,
    WorkingHoursPerWeekHeading,
    WorkingHoursPerDayHeading,
    ExtraHoursHeading,
    WorkDetailsHeading,

    Balance,
    Required,
    Overall,
    CarryoverBalance,
    CategoryShiftplan,
    CategoryExtraWork,
    CategoryVacation,
    CategoryVacationHours,
    CategoryVacationDays,
    CategorySickLeave,
    CategoryHolidays,
    CategoryUnavailable,
    CategoryUnpaidLeave,
    CategoryVolunteerWork,
    CategoryCustom,

    CapPlannedHoursLabel,
    CapPlannedHoursHelp,

    VacationDaysLabel,
    VacationCarryoverLabel,

    ShowDetails,
    HideDetails,

    Hours,
    HoursShort,
    Days,

    AddEntry,
    WorkHoursDescription,
    UnavailableDescription,
    ActionsLabel,
    ShowFullYearLabel,
    ShowUntilNowLabel,
    AddWorkDetailsLabel,

    CurrentWeekNote,

    // Add extra hours form
    AddExtraHoursFormTitle,
    EditExtraHoursFormTitle,
    EditExtraHourLabel,
    ExtraHoursConflictNotice,
    Category,
    AmountOfHours,
    AmountOfDays,
    Description,
    When,
    Submit,
    Cancel,
    /// Schließen-Button (aria-label) im globalen Fehler-Banner (`ErrorView`).
    ErrorBannerDismiss,

    // Add extra hours choice form
    AddExtraHoursChoiceTitle,
    AddVacationTitle,
    AddHolidaysTitle,
    AddSickLeaveTitle,
    WeekLabel,
    FullWeekLabel,

    // Non-prod warnings
    NonProdWarning,
    NonProdWarningDetails,

    // Not authenticated and home page
    WelcomeTitle,
    PleaseLogin,
    PleaseChoose,

    // Employee work details form
    AddWorkDetailsFormTitle,
    FromLabel,
    ToLabel,
    WorkdaysLabel,
    WorkdaysHelp,
    ExpectedHoursPerWeekLabel,
    ExpectedHoursPerWeekHelp,
    ExpectedHours,
    DaysPerWeekLabel,
    DaysPerWeekHelp,
    VacationEntitlementsPerYearLabel,
    VacationEntitlementsPerYearHelp,
    DynamicHourLabel,
    DynamicHourHelp,
    HolidaysInHoursLabel,
    WorkdaysInHoursLabel,

    // Slot edit
    SlotEditTitle,
    SlotNewTitle,
    SlotEditExplanation,
    SlotEditValidUntilExplanation,
    WeekdayLabel,
    MinPersonsLabel,
    SaveLabel,
    CancelLabel,
    SlotEditSaveError,
    SlotEditModeScopeLabel,
    SlotEditModeFromThisWeek,
    SlotEditModeThisWeekOnly,
    SlotEditModeThisWeekOnlyHint,

    // Custom extra hours management
    CustomExtraHoursManagement,
    Name,
    ModifiesBalance,
    Actions,
    AddNew,
    Save,
    Edit,
    Delete,
    Create,
    ConfirmDelete,

    // Billing period management
    BillingPeriods,
    BillingPeriodDetails,
    CreateNewBillingPeriod,
    BillingPeriod,
    StartDate,
    EndDate,
    CreatedAt,
    CreatedBy,
    DeletedAt,
    DeletedBy,
    Active,
    Deleted,
    SalesPersons,
    BasicInformation,
    LoadingBillingPeriods,
    LoadingBillingPeriodDetails,
    CreateBillingPeriod,
    Period,
    NoSalesPersonsInBillingPeriod,
    SalesPersonsIncluded,
    FilterSalesPersonsByName,
    NoSalesPersonsMatchFilter,
    ShowActive,
    ShowInactive,
    ShowPaid,
    ShowUnpaid,
    CommittedVoluntaryLabel,
    CommittedVoluntaryHelp,
    EmployeesShowAll,
    Values,
    Delta,
    YtdFrom,
    YtdTo,
    FullYear,
    InvalidBillingPeriodId,
    SelectEndDateForNewBillingPeriod,

    // Text templates
    TemplateEngine,
    TemplateEngineTera,
    TemplateEngineMiniJinja,
    TextTemplateManagement,
    TemplateType,
    TemplateText,
    AddNewTemplate,
    EditTemplate,
    CustomReports,
    GenerateReport,
    SelectTemplate,
    GeneratingReport,
    GeneratedReport,
    CreateNewTemplate,
    Saving,
    TemplateName,

    // User management
    UserManagement,
    UserDetails,
    SalesPersonDetails,
    Users,
    UsersCount,
    SalesPersonsCount,
    NoUsersFound,
    AddFirstUserBelow,
    NoSalesPersonsFound,
    CreateFirstSalesPersonBelow,
    DeleteUser,
    AddNewUser,
    CreateUser,
    CreateNewSalesPerson,
    ManageRolesAndPermissions,
    RoleAssignments,
    RolesCount,
    NoRolesAvailable,
    ContactAdministratorForRoles,
    BackToUserManagement,
    ShiftplanColor,
    ColorPreview,
    Settings,
    ThisPersonReceivesPayment,
    ThisPersonIsInactive,
    UserAccount,
    ConnectUserAccount,
    // User invitations
    UserInvitations,
    UserInvitationsLoadError,
    GenerateInvitation,
    InvitationLink,
    RevokeInvitation,
    RevokeSession,
    InvitationStatus,
    ExpirationHours,
    InvitationCopied,
    Valid,
    Expired,
    Redeemed,
    SessionRevoked,
    NoInvitationsFound,
    GenerateFirstInvitation,
    InvitationsCount,
    GenerateNewInvitation,
    OptionalExpirationHours,
    SaveChanges,
    LoadingSalesPersonDetails,
    SalesPersonSavedSuccessfully,
    EditSalesPersonInformation,
    CreateNewSalesPersonTitle,
    Paid,
    Volunteer,
    Inactive,
    Login,
    LogoutUser,
    ShiftplanReport,
    GenerateShiftplanReport,
    ShiftplanReportGenerated,
    CopyToClipboard,
    CopiedToClipboard,
    CopyFailed,

    // Delete billing period
    DeleteBillingPeriod,
    ConfirmDeleteBillingPeriod,
    DeleteBillingPeriodError,

    // My Shifts page
    MyShifts,
    NoShiftsFound,

    // Day view
    ViewModeWeek,
    ViewModeDay,

    // Weekly overview chart
    ChartRequiredHours,
    PreviousYear,
    NextYear,
    WeekShort,

    // Shiftplan assignments
    ShiftplanAssignments,
    ShiftplanAssignmentsInfo,
    PermissionLevelAvailable,
    PermissionLevelPlannerOnly,
    BookingForbidden,

    // Employees page
    SearchPlaceholder,
    OtherHours,
    More,
    BackToList,
    HoursUnderTarget,
    HoursOverTarget,
    TargetReached,

    // User management page
    ColumnLinkedUser,
    ColumnLinkedSalesPerson,
    ColumnRoles,
    ColumnType,
    Unlinked,
    DeleteUserConfirmTitle,
    DeleteUserConfirmBody,

    // Personen-Verzeichnis (Phase 62 — PADM-01, PADM-06)
    /// Spaltenkopf der Benutzernamen-Spalte in `page/user_management.rs`.
    /// Bewusst ein neuer Key statt Wiederverwendung von `ColumnLinkedUser`:
    /// seit D-62-03 zeigt jede Zeile einen Benutzernamen-Wert, „Verknuepfter
    /// Benutzer" waere semantisch falsch.
    ColumnUsername,
    /// Auspraegungs-Badge einer verknuepften Zeile (Sales Person + Benutzer).
    PersonKindLinked,
    /// Auspraegungs-Badge einer Zeile, die nur eine Sales Person traegt.
    PersonKindSalesPersonOnly,
    /// Auspraegungs-Badge einer Zeile, die nur ein Benutzerkonto traegt.
    PersonKindUserOnly,
    /// Ueberschrift des Leer-Zustands, wenn die Suche im Personen-Verzeichnis
    /// nichts findet.
    PersonDirectorySearchEmptyHeading,
    /// Fliesstext desselben Leer-Zustands.
    PersonDirectorySearchEmptyBody,

    // Personen-Detailansicht (Phase 63 — PADM-02, PADM-03, PADM-04, PADM-05, PADM-07)
    // Seitenrahmen
    /// Verknuepfungs-Zeile der Detailansicht, nur bei `PersonKind::Linked`.
    /// Bewusst Fliesstext ohne Farbfuellung — ein farbiges Badge wurde im
    /// Phase-62-UAT wegen Farbkollision mit dem Bezahlt/Freiwillig-Chip entfernt.
    PersonDetailLinkedNote,
    /// Leer-Zustand, wenn der Detail-Ladepfad 404 liefert (veralteter Bookmark).
    PersonDetailNotFound,

    // Anlege-Dialog
    /// D-63-03: der EINE Anlege-Einstieg. Ersetzt die beiden heutigen Knoepfe
    /// („Neuen Verkaeufer erstellen" / „Neuen Benutzer hinzufuegen") in der
    /// Toolbar von `page/user_management.rs` und dient zugleich als Dialogtitel —
    /// deshalb genau ein Key, kein Duplikat fuer den Titel.
    CreatePersonEntry,
    /// Feldbeschriftung „Anzeigename" im Anlege-Dialog.
    CreatePersonEntryDisplayName,
    /// Umschalter 1: Der neue Eintrag bekommt ein Login.
    CreatePersonEntryWantsLogin,
    /// Umschalter 2: Der neue Eintrag bekommt einen Verkaeufer-Datensatz.
    CreatePersonEntryWantsSalesPerson,
    /// Dauerhafter Hinweis unter den beiden Umschaltern: mindestens einer muss
    /// an sein. Der Server validiert unabhaengig davon (ASVS V5).
    CreatePersonEntryValidationHint,
    /// Primaerknopf des Anlege-Dialogs.
    CreatePersonEntrySubmit,

    // Facet-Add
    /// PADM-03, D-63-02: woertliche Seed-Benennung, nicht umbenennen.
    AddLoginToEntry,
    /// PADM-03, D-63-02: woertliche Seed-Benennung, nicht umbenennen.
    AddSalesPersonToEntry,

    // Missing-Facet-Karte
    /// Ueberschrift der Karte, die den fehlenden Benutzer-Teil ersetzt.
    MissingLoginHeading,
    /// Fliesstext derselben Karte.
    MissingLoginBody,
    /// Ueberschrift der Karte, die den fehlenden Verkaeufer-Teil ersetzt.
    MissingSalesPersonHeading,
    /// Fliesstext derselben Karte.
    MissingSalesPersonBody,

    // Kandidaten-Picker
    /// Sekundaer-Aktion neben der Login-Karte und zugleich Titel des
    /// Kandidaten-Picker-Dialogs (Benutzer-Variante) — nur ein Key.
    LinkExistingUser,
    /// Sekundaer-Aktion neben der Verkaeufer-Karte und zugleich Titel des
    /// Kandidaten-Picker-Dialogs (Verkaeufer-Variante) — nur ein Key.
    LinkExistingSalesPerson,
    /// Leer-Zustand des Pickers, wenn kein unverknuepftes Benutzerkonto existiert.
    CandidatePickerEmptyUser,
    /// Leer-Zustand des Pickers, wenn kein unverknuepfter Verkaeufer existiert.
    CandidatePickerEmptySalesPerson,
    /// Primaerknopf des Kandidaten-Pickers.
    LinkCandidateConfirm,
    /// Toast bei HTTP 409 (D-61-04): das Ziel wurde zwischen Laden und Absenden
    /// anderweitig verknuepft.
    PersonLinkConflict,

    // Verknuepfung loesen
    /// D-63-05: harmlos und umkehrbar — deshalb Sekundaer-, keine
    /// Danger-Beschriftung. Dient auch als Beschriftung des Bestaetigungsknopfes.
    UnlinkAction,
    /// Titel der Bestaetigung zum Loesen der Verknuepfung.
    UnlinkConfirmTitle,
    /// Fliesstext der Bestaetigung, parametrisch ueber `{name}`.
    UnlinkConfirmBody,

    // Login loeschen
    /// Danger-Aktion am Fuss des Rollen-/Einladungs-Blocks (D-63-05: getrennt
    /// von der Verkaeufer-Loeschung, nie ein Sammelknopf).
    DeleteLoginAction,
    /// Titel der Login-Loesch-Bestaetigung.
    DeleteLoginConfirmTitle,
    /// D-63-08: woertlich festgelegter Satz. Nicht umformulieren, nicht kuerzen,
    /// nicht mit dem Zusatz-Key zusammenziehen.
    DeleteLoginConfirmBody,

    // Verkaeufer loeschen
    /// Danger-Aktion am Fuss des Stammdaten-/Schichtplan-Blocks (D-63-05).
    DeleteSalesPersonAction,
    /// Titel der Verkaeufer-Loesch-Bestaetigung.
    DeleteSalesPersonConfirmTitle,
    /// D-63-08: woertlich festgelegter Satz. Nicht umformulieren, nicht kuerzen,
    /// nicht mit dem Zusatz-Key zusammenziehen.
    DeleteSalesPersonConfirmBody,
    /// D-63-06 (Auflage): nennt „inaktiv setzen" als schonende Alternative,
    /// parametrisch ueber `{name}`.
    DeleteSalesPersonConfirmHint,

    // Gemeinsame Zusaetze beider Loesch-Bestaetigungen
    /// Zusatz unter dem jeweiligen D-63-08-Satz.
    DeleteConfirmIrreversible,
    /// Zusatz, der nur erscheint, wenn die geloeschte Auspraegung die letzte des
    /// Eintrags ist — dann verschwindet der Eintrag selbst.
    DeleteConfirmLastFacet,

    // Impersonation (Phase 32 — D-32-08)
    /// Person-list action label ("Act as this person" / "Als diese Person agieren").
    ImpersonateActAs,
    /// Banner body with `{user}` placeholder (e.g. "You are acting as {user}.").
    ImpersonateBanner,
    /// Stop button in the amber banner ("Stop impersonation" / "Impersonation beenden").
    ImpersonateStop,
    /// P10 known-limitation hint shown in the banner (D-32-02a).
    ImpersonateP10Hint,

    // Working-hours mini overview (cards / table layout toggle)
    WorkingHoursLayoutCards,
    WorkingHoursLayoutTable,
    WorkingHoursTableEmployee,
    WorkingHoursTableActual,
    WorkingHoursTableTarget,
    WorkingHoursTableUtilization,
    WorkingHoursTableTotal,

    // Absence management (Phase 8)
    // Page-Level
    AbsencePageTitle,
    AbsencePageSubtitle,
    AbsenceMenuLabel,
    // Primary CTA
    AbsenceNewBtn,
    AbsenceModalCreateBtn,
    AbsenceModalSaveBtn,
    AbsenceModalCancelBtn,
    AbsenceModalDeleteBtn,
    // Empty State
    AbsenceEmptyFilterHeading,
    AbsenceEmptyFilterBody,
    AbsenceEmptySelfHeading,
    AbsenceEmptySelfBody,
    // Form Labels & Hints
    AbsenceFieldEmployee,
    AbsenceFieldCategory,
    AbsenceFieldFrom,
    AbsenceFieldTo,
    AbsenceFieldDescription,
    AbsenceFieldDescriptionHint,
    AbsenceModalCreateSubtitle,
    AbsenceModalEditSubtitle,
    AbsencePreviewHeader,
    AbsencePreviewFooter,
    // Categories
    AbsenceCategoryVacation,
    AbsenceCategorySickLeave,
    AbsenceCategoryUnpaidLeave,
    AbsenceFilterCategoryLabel,
    AbsenceFilterCategoryAll,
    AbsenceFilterPersonLabel,
    AbsenceFilterPersonAll,
    AbsenceGroupEmployees,
    AbsenceGroupVolunteers,
    AbsenceFilterStatusLabel,
    AbsenceFilterStatusAll,
    // Status
    AbsenceStatusActive,
    AbsenceStatusPlanned,
    AbsenceStatusFinished,
    // Liste-Spaltenheader
    AbsenceColEmployee,
    AbsenceColRange,
    AbsenceColCategory,
    AbsenceColStatus,
    AbsenceColWarnings,
    AbsenceDayUnit,
    AbsenceDaysUnit,
    AbsenceOneWeek,
    // VacationEntitlementCard
    VacationEntitlementHero,
    VacationDaysRemaining,
    VacationCardSelfTitle,
    VacationCardSelfSubtitle,
    VacationCardTeamTitle,
    VacationCardTeamSubtitle,
    VacationStatContract,
    VacationStatCarryover,
    VacationStatUsed,
    VacationStatPending,
    VacationStatRemaining,
    VacationPerPersonHeader,
    VacationPerPersonShowAll,
    VacationPerPersonShowLess,
    // Phase 28 (VAC-OFFSET-01, D-28-07/D-28-08): HR inline offset editor labels.
    VacationOffsetComputedLabel,
    VacationOffsetLabel,
    // Statistik-Cards
    AbsenceStatSickLeaveDays,
    AbsenceStatUnpaidDays,
    AbsenceStatActive,
    // Errors & Warnings
    AbsenceErrorRangeInverted,
    AbsenceErrorSelfOverlapHeader,
    AbsenceErrorSelfOverlapBody,
    AbsenceErrorVersionConflictHeader,
    AbsenceErrorVersionConflictBody,
    AbsenceErrorVersionConflictReload,
    AbsenceErrorNetwork,
    AbsenceWarningHeaderSingular,
    AbsenceWarningHeaderPlural,
    AbsenceWarningAcknowledgeBtn,
    AbsenceWarningOverlapsBooking,
    AbsenceWarningOverlapsManual,
    // Destructive Confirmation
    AbsenceDeleteConfirmTitle,
    AbsenceDeleteConfirmBody,
    AbsenceDeleteConfirmBtn,
    AbsenceDeleteCancelBtn,
    // Employee Work Details Destructive Confirmation
    EmployeeWorkDetailsDeleteBtn,
    EmployeeWorkDetailsDeleteConfirmTitle,
    EmployeeWorkDetailsDeleteConfirmBody,
    EmployeeWorkDetailsDeleteConfirmBtn,
    // Filter
    AbsenceFilterShowPast,
    AbsenceFilterCounter,

    // Phase 8.3 — Halbtag-Support (Absence).
    AbsenceFieldDayFraction,
    AbsenceDayFractionFull,
    AbsenceDayFractionHalf,
    AbsenceFieldDayFractionFullHint,
    AbsenceFieldDayFractionHalfHint,
    AbsencePreviewFooterHalfDay,

    // AbsenceConvertModal i18n keys (Phase 8.6: renamed from CutoverManualConvert* /
    // CutoverEdit* namespace; used by `component/absence_convert_modal.rs`).
    AbsenceConvertModalTitle,
    AbsenceConvertModalHelp,
    AbsenceConvertAmountLabel,
    AbsenceConvertStartLabel,
    AbsenceConvertEndLabel,
    AbsenceConvertBtnSubmit,
    AbsenceConvertBtnCancel,
    AbsenceConvertErrStartAfterEnd,

    // Phase 8.5 Plan 06 — Stundenbasierte Marker inline in Absence-Liste.
    /// Badge-Text auf der HourlyMarkerRow ("stundenbasiert" / "hours-based" / …).
    AbsenceHourlyBadge,
    /// Button-Label „Stunden bearbeiten" (self+hr, D-08).
    AbsenceEditHoursAction,
    /// Button-Label „In Zeitraum umwandeln" (HR-only, D-09).
    AbsenceConvertToRangeAction,
    /// Suffix für die Stundenanzahl in der Marker-Row (De: „Std.", En: „hrs").
    AbsenceHourlyAmountLabel,
    /// Tooltip/aria-label für den ⚠️-Indikator in Spalte 1 der HourlyMarkerRow
    /// (Zweck: „Noch nicht in einen Zeitraum umgewandelt — bitte konvertieren").
    /// Phase 20 Plan 01 — UV-03.
    AbsenceHourlyWarnIndicator,

    // Phase 8.5 Plan 07 — Soft-Migration-Hinweis im Working-Hours-Dialog (D-10/D-11).
    /// Empfehlungs-Satz unter dem Kategorie-Select wenn Vacation/SickLeave/UnpaidLeave gewählt.
    ExtraHoursAbsenceHint,
    /// Link-Text im Hinweis (De: „Zu Abwesenheiten", En: „Go to absences").
    ExtraHoursAbsenceHintLink,

    // Quick-260613-jxe — Year navigation on the Absences page.
    /// Aria-label / title for the "previous year" button (◀).
    AbsenceYearNavPrev,
    /// Aria-label / title for the "next year" button (▶).
    AbsenceYearNavNext,

    // Phase 9 — Booking-Flow Reverse-Warnings (FUI-A-05).
    /// Banner-Titel wenn genau 1 Buchungs-Konflikt vorliegt.
    BookingWarningDialogHeaderSingular,
    /// Banner-Titel wenn N > 1 Buchungs-Konflikte vorliegen (Platzhalter `{count}`).
    BookingWarningDialogHeaderPlural,
    /// Schließen-Button im Warnungs-Banner (aria-label).
    BookingWarningDismiss,
    /// Pro-Item-Text wenn Mitarbeiter am gebuchten Tag abwesend ist (Platzhalter `{person}`, `{date}`, `{category}`).
    BookingWarningOnAbsenceDay,
    /// Pro-Item-Text wenn Mitarbeiter in der gebuchten KW als nicht verfügbar markiert ist (Platzhalter `{person}`, `{week}`, `{year}`, `{day}`).
    BookingWarningOnUnavailableDay,
    /// Pro-Item-Text wenn das Bezahlt-Limit überschritten ist (Platzhalter `{current}`, `{max}`).
    BookingWarningPaidLimitExceeded,

    // Phase 22 — HR-only employee statistics block (STAT-01/STAT-02).
    /// Heading of the HR-only statistics block on the employee detail page.
    StatisticsHeading,
    /// Label for the average worked hours per week row.
    AverageWorkedHoursPerWeek,
    /// Label for the included weeks row.
    StatisticsIncludedWeeks,

    // Phase 47 — Wochentag-Anwesenheits-Muster (RPT-02/RPT-03).
    // Retires the v2.1 `Ø Std/Anwesenheitstag` keys (removed).
    /// Short weekday label for Monday (e.g. "Mo" / "Mon" / "Po").
    WeekdayShortMon,
    /// Short weekday label for Tuesday.
    WeekdayShortTue,
    /// Short weekday label for Wednesday.
    WeekdayShortWed,
    /// Short weekday label for Thursday.
    WeekdayShortThu,
    /// Short weekday label for Friday.
    WeekdayShortFri,
    /// Short weekday label for Saturday.
    WeekdayShortSat,
    /// Short weekday label for Sunday.
    WeekdayShortSun,
    /// Tooltip text for the weekday-attendance distribution row.
    WeekdayAttendanceTooltip,
    /// Placeholder text when `counted_calendar_weeks == 0`.
    WeekdayAttendanceEmpty,
    /// Short label for the weekday-attendance distribution row (v2.2 post-ship).
    WeekdayAttendanceLabel,
    /// v2.2.1: table column headers for the weekday attendance table.
    WeekdayAttendanceColDay,
    WeekdayAttendanceColCount,
    WeekdayAttendanceColHours,
    WeekdayAttendanceColShare,
    WeekdayAttendanceRowTotal,

    // Phase 23 — Slot paid-capacity editor (FUI-02, D-23-01/D-23-02/D-23-06).
    /// Label for the `max_paid_employees` number field in the slot editor.
    MaxPaidEmployeesLabel,
    /// Hint below the `max_paid_employees` field ("empty = no limit").
    MaxPaidEmployeesHint,
    /// Non-blocking inline banner when the entered limit is below the current
    /// paid count (placeholders `{current}`, `{limit}`).
    MaxPaidEmployeesOverageHint,

    // Phase 24 — Paid-limit enforcement config (D-24-06, D-24-03, D-24-05).
    /// Settings page toggle label for the paid-limit enforcement feature.
    SettingsPaidLimitToggleLabel,
    /// Settings page toggle description (one-liner explaining the effect).
    SettingsPaidLimitToggleDescription,
    /// Settings page toggle: button text when enforcement is ON (hard mode).
    SettingsPaidLimitToggleOn,
    /// Settings page toggle: button text when enforcement is OFF (soft/warning-only).
    SettingsPaidLimitToggleOff,
    /// Settings page: inline success flash after saving the toggle.
    SettingsSaved,
    /// Settings page: inline error shown when the toggle PUT fails.
    SettingsSaveError,
    /// Settings page Card 2 label — holiday auto-credit activation date (Phase 25 D-25-06).
    SettingsHolidayAutoCreditLabel,
    /// Settings page Card 2 description — explains the cutoff date effect.
    SettingsHolidayAutoCreditDescription,
    /// Settings page Card 2 Save button label.
    SettingsHolidayAutoCreditSave,
    /// Settings page Card 2 Clear button label (and implicit disable action).
    SettingsHolidayAutoCreditClear,
    /// Settings page Card 2 hint shown when no date is set (automation off).
    SettingsHolidayAutoCreditUnsetHint,
    /// Settings page Card 2b label — short-day slot clipping activation date (Phase 51 D-51-07 / SHC-06).
    SettingsShortdayClippingLabel,
    /// Settings page Card 2b description — explains the cutoff date effect on short-day clipping.
    SettingsShortdayClippingDescription,
    /// Settings page Card 2b hint shown when no date is set (clipping off).
    SettingsShortdayClippingUnsetHint,
    /// Shiftplan overage section heading (D-24-03, persistent, all roles).
    ShiftplanPaidOverageSectionHeader,
    /// Shiftplan overage row per slot (placeholders `{slot}`, `{current}`, `{max}`).
    ShiftplanPaidOverageRow,
    /// Inline hard-block error at the booking slot when paid limit is enforced (D-24-05).
    BookingBlockedPaidLimit,
    // ── Phase 26 NAV-01 — bidirectional cross-navigation links ───────────────
    /// Navigation link label: Sales user → own absences page (Phase 26 NAV-01).
    NavToMyAbsences,
    /// Navigation link label: HR user → per-employee absences page (Phase 26 NAV-01).
    NavToEmployeeAbsences,
    /// Navigation link label: Absences page (Sales) → own time-account / employee details (Phase 26 NAV-01).
    NavToMyTimeAccount,
    /// Navigation link label: Absences page (HR, person selected) → EmployeeDetails report (Phase 26 NAV-01).
    NavToEmployeeReport,

    // Phase 33 — Special Days Settings Card-3 + Shiftplan dropdown (SPD-04).
    /// Card-3 section heading label ("Sondertage" / "Special Days" / "Zvláštní dny").
    SettingsSpecialDaysSectionLabel,
    /// Card-3 section description below the heading.
    SettingsSpecialDaysSectionDescription,
    /// Year picker label in Card-3 ("Jahr" / "Year" / "Rok").
    SettingsSpecialDaysYearLabel,
    /// Date input label in the Card-3 create form ("Datum" / "Date" / "Datum").
    SettingsSpecialDaysDateLabel,
    /// Type selector label in the Card-3 create form ("Typ" / "Type" / "Typ").
    SettingsSpecialDaysTypeLabel,
    /// Type selector option: holiday ("Feiertag" / "Holiday" / "Svátek").
    SettingsSpecialDaysTypeHoliday,
    /// Type selector option: short day ("Kurzer Tag" / "Short Day" / "Zkrácený den").
    SettingsSpecialDaysTypeShortDay,
    /// Time-of-day input label (conditional, shown for ShortDay).
    SettingsSpecialDaysTimeLabel,
    /// Submit button label in the Card-3 create form ("Sondertag anlegen" / "Add Special Day" / "Přidat zvláštní den").
    SettingsSpecialDaysAddBtn,
    /// Empty state body in the Card-3 list; `{year}` placeholder for the selected year.
    SettingsSpecialDaysEmptyBody,
    /// Inline hint in Row D when the chosen date already has a special day entry.
    SettingsSpecialDaysDuplicateHint,
    /// Delete button label in the Card-3 list row ("Löschen" / "Delete" / "Smazat").
    SettingsSpecialDaysDeleteBtn,
    /// Inline error shown below the list after a failed delete.
    SettingsSpecialDaysDeleteError,
    /// Calendar-week abbreviation used in the date context string ("KW" / "W" / "KT").
    SettingsSpecialDaysCalendarWeekAbbr,
    /// Shiftplan per-day dropdown label: holiday type ("Feiertag" / "Holiday" / "Svátek").
    ShiftplanDayTypeHoliday,
    /// Shiftplan per-day dropdown label: short day type ("Kurzer Tag" / "Short Day" / "Zkrácený den").
    ShiftplanDayTypeShortDay,
    /// Shiftplan per-day dropdown label: no special day ("Nichts" / "None" / "Nic").
    ShiftplanDayTypeNone,
    /// Shiftplan inline ShortDay time-prompt confirm button ("Uhrzeit speichern" / "Save time" / "Uložit čas").
    ShiftplanDayShortDayConfirm,

    // Week status (KW-Status) — WST-05 / D-39-09
    /// KW-Status label: Unset ("Kein" / "None" / "Žádný").
    WeekStatusUnset,
    /// KW-Status label: InPlanning ("In Planung" / "In planning" / "V plánování").
    WeekStatusInPlanning,
    /// KW-Status label: Planned ("Geplant" / "Planned" / "Naplánováno").
    WeekStatusPlanned,
    /// KW-Status label: Locked ("Gesperrt" / "Locked" / "Uzamčeno").
    WeekStatusLocked,
    /// Error banner shown when saving the KW-Status failed.
    WeekStatusSetError,
    /// Aria-label for the KW-Status change control (dropdown trigger).
    WeekStatusChangeAriaLabel,
    // Phase 46 (HYG-04): Schichtplan-Struktur-Dropdown (page/shiftplan.rs).
    /// Shiftplan dropdown label: switch into structure-edit mode.
    ShiftplanEditStructure,
    /// Shiftplan dropdown label: switch back to normal view.
    ShiftplanNormalMode,
    /// Shiftplan dropdown label: create a new slot.
    ShiftplanNewSlot,

    // Phase 48 (EXP-02 / EXP-03) — Nextcloud PDF export admin-settings card.
    /// Card title on the admin Settings page.
    SettingsPdfExportTitle,
    /// Short description below the title (one-liner explanation).
    SettingsPdfExportHelp,
    /// Enabled-toggle label.
    SettingsPdfExportEnabled,
    /// Nextcloud URL field label.
    SettingsPdfExportUrl,
    /// WebDAV user field label.
    SettingsPdfExportUser,
    /// App-token field label.
    SettingsPdfExportToken,
    /// Placeholder shown inside the token password input — explains that an
    /// empty value keeps the existing token.
    SettingsPdfExportTokenPlaceholder,
    /// Target folder field label (WebDAV path).
    SettingsPdfExportTargetFolder,
    /// Weeks horizon field label.
    SettingsPdfExportWeeksHorizon,
    /// Cron schedule field label.
    SettingsPdfExportCronSchedule,
    /// Save button label.
    SettingsPdfExportSave,
    /// Inline banner after successful save.
    SettingsPdfExportSaveSuccess,
    /// Inline banner when save fails.
    SettingsPdfExportSaveError,
    /// "Export now" button label.
    SettingsPdfExportTriggerNow,
    /// Inline banner after the trigger has been accepted (204).
    SettingsPdfExportTriggerNowSuccess,
    /// Inline banner when the trigger call fails.
    SettingsPdfExportTriggerNowError,
    /// Prefix for the "last success" status line ("Last success: {timestamp}").
    SettingsPdfExportLastSuccess,
    /// Prefix for the "last error" status line ("Last error: {timestamp} — {message}").
    SettingsPdfExportLastError,
    /// Shown when neither `last_success_at` nor `last_error_at` is set.
    SettingsPdfExportStatusEmpty,

    // ─── Phase 56-05: F4 Automatische-Freiwilligen-Umbuchung admin card ──────
    /// Card title ("Automatic voluntary rebooking").
    SettingsVoluntaryRebookingTitle,
    /// Short description below the title.
    SettingsVoluntaryRebookingHelp,
    /// Stichtag (activation-date) field label.
    SettingsVoluntaryRebookingActiveFromLabel,
    /// Hint shown when no Stichtag is set after load (feature off).
    SettingsVoluntaryRebookingActiveFromUnsetHint,
    /// Backfill sub-section title.
    SettingsVoluntaryRebookingBackfillTitle,
    /// Backfill "from week" input label.
    SettingsVoluntaryRebookingFromWeekLabel,
    /// Placeholder for the from-week input (format hint `YYYY-Www`).
    SettingsVoluntaryRebookingFromWeekPlaceholder,
    /// Dry-run button label.
    SettingsVoluntaryRebookingDryRun,
    /// Apply button label.
    SettingsVoluntaryRebookingApply,
    /// Preview-table column header: person.
    SettingsVoluntaryRebookingColPerson,
    /// Preview-table column header: week.
    SettingsVoluntaryRebookingColWeek,
    /// Preview-table column header: voluntary Ist.
    SettingsVoluntaryRebookingColIst,
    /// Preview-table column header: voluntary Soll.
    SettingsVoluntaryRebookingColSoll,
    /// Preview-table column header: committed voluntary.
    SettingsVoluntaryRebookingColCommitted,
    /// Preview-table column header: excess.
    SettingsVoluntaryRebookingColExcess,
    /// Preview-table column header: would-book flag.
    SettingsVoluntaryRebookingColWouldBook,
    /// Preview-table column header: skipped / reason.
    SettingsVoluntaryRebookingColSkipped,
    /// Preview summary line ("N candidates, M already processed").
    SettingsVoluntaryRebookingPreviewSummary,
    /// Empty-state when the preview has no candidates.
    SettingsVoluntaryRebookingPreviewEmpty,
    /// Banner shown while a dry-run/apply request is in flight.
    SettingsVoluntaryRebookingRunning,
    /// Banner shown when a backfill request fails.
    SettingsVoluntaryRebookingError,

    // ─── Phase 54: HR-only Freiwillig-Stunden-Konto (VOL-STAT-01/02) ────────
    /// Label fuer den Ist-Wert pro Vertragswoche ("Freiwillig Ø / Woche").
    VoluntaryHoursIstPerWeek,
    /// Label fuer den Soll-Wert ("Freiwillig Soll").
    VoluntaryHoursSoll,
    /// Label fuer den Delta-Wert ("Freiwillig Delta").
    VoluntaryHoursDelta,
    /// Label fuer den Erfuellungsgrad in Prozent ("Freiwillig Erfuellungsgrad").
    VoluntaryHoursFulfillment,

    // ─── VOL-LIST-01: Freiwilligen-Abschnitt in der Stundentabelle ──────────
    // Die Freiwilligen stehen in DERSELBEN Tabelle wie die bezahlten
    // Mitarbeitenden (User-Entscheid 2026-12-01), darunter. Sie brauchen
    // deshalb KEINE eigenen Spaltenkoepfe — die Spalten der Stundentabelle
    // (`WorkingHoursTable*`) gelten fuer beide Abschnitte. Es bleibt nur
    // die Zwischenueberschrift — mehr Text will der Abschnitt nicht
    // (User-Rueckmeldung 2026-12-01).
    /// Zwischenueberschrift des Freiwilligen-Abschnitts in der Stundentabelle.
    VolunteerOverviewTitle,

    // ─── Phase 55: Manuelle Umbuchung + HR-Alert (F3 + F5) ──────────────────
    // Copywriting-Contract siehe 55-UI-SPEC.md. Alle 27 Keys muessen in
    // de/en/cs vollstaendig sein (Test-Gate i18n_rebooking_keys_present_in_all_locales).

    // HR-Alert-Banner (F5) — 2 Keys.
    /// Banner-Text mit Platzhaltern `{balance}` + `{voluntary}`.
    RebookingAlertBannerText,
    /// Klickbarer Action-Hinweis rechts im Banner ("Vorschlag pruefen \u{2192}").
    RebookingAlertBannerAction,

    // Suggestion-Modal (F5) — 10 Keys.
    /// Modal-Titel ("Umbuchungs-Vorschlag").
    RebookingSuggestionModalTitle,
    /// IST-Spalten-Header ("Ist").
    RebookingColIst,
    /// DANN-Spalten-Header ("Dann").
    RebookingColDann,
    /// Zeilen-Label Stundenkonto ("Stundenkonto").
    RebookingRowBalance,
    /// Zeilen-Label Freiwillig Ist ("Freiwillig Ist").
    RebookingRowVoluntaryIst,
    /// Zeilen-Label Freiwillig Soll ("Freiwillig Soll").
    RebookingRowVoluntarySoll,
    /// Zeilen-Label Freiwillig Delta ("Freiwillig Delta").
    RebookingRowVoluntaryDelta,
    /// Hervorgehobene Vorschlags-Zeile mit `{hours}`-Platzhalter.
    RebookingProposedHours,
    /// Approve-Button ("Bestaetigen").
    RebookingApprove,
    /// Reject-Button ("Ablehnen").
    RebookingReject,

    // Manual-Rebooking-Modal (F3) — 11 Keys.
    /// Modal-Titel ("Manuelle Umbuchung").
    ManualRebookingModalTitle,
    /// Trigger-Button-Label in der TopBar ("Umbuchung anlegen").
    RebookingManualTrigger,
    /// Feld-Label Richtung ("Richtung").
    RebookingDirectionLabel,
    /// Richtungs-Option Freiwillig -> Bezahlt.
    RebookingDirectionVolunteerToExtra,
    /// Richtungs-Option Bezahlt -> Freiwillig.
    RebookingDirectionExtraToVolunteer,
    /// Feld-Label Menge ("Menge (Stunden)").
    RebookingAmountLabel,
    /// Feld-Label Woche ("Woche (KW)").
    RebookingWeekLabel,
    /// Feld-Label Jahr ("Jahr").
    RebookingYearLabel,
    /// Vorschau-Zeile mit `{direction}`, `{hours}`, `{week}`, `{year}`.
    RebookingPreview,
    /// Submit-Button im Manual-Modal ("Umbuchung anlegen").
    RebookingManualSubmit,
    /// Cancel-Button ("Abbrechen").
    RebookingCancel,

    // Fehler / Zustaende — 4 Keys.
    /// Inline-Fehler 409 UNIQUE-Slot belegt (Manual-Modal).
    RebookingErrorSlotTaken,
    /// Submit-Defense: Menge <= 0.
    RebookingErrorAmount,
    /// Generischer Fehler (Netzwerk / 409-Race im Suggestion-Modal).
    RebookingErrorGeneric,
    /// Empty-State im Suggestion-Modal (Vorschlag beim Oeffnen weg).
    RebookingSuggestionEmpty,
}

pub fn generate(locale: Locale) -> I18n<Key, Locale> {
    let mut i18n = I18n::new(locale, Locale::En);

    match locale {
        Locale::En => en::add_i18n_en(&mut i18n),
        Locale::De => de::add_i18n_de(&mut i18n),
        Locale::Cs => cs::add_i18n_cs(&mut i18n),
    }

    i18n
}

pub type I18nType = I18n<Key, Locale>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i18n_employees_keys_present_in_all_locales() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::SearchPlaceholder,
                Key::OtherHours,
                Key::More,
                Key::BackToList,
                Key::HoursUnderTarget,
                Key::HoursOverTarget,
                Key::TargetReached,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn i18n_employees_keys_match_german_reference() {
        let de = generate(Locale::De);
        assert_eq!(de.t(Key::OtherHours).as_ref(), "Sonstige Stunden");
        assert_eq!(de.t(Key::More).as_ref(), "Mehr");
        assert_eq!(de.t(Key::BackToList).as_ref(), "Zurück");
    }

    /// Regression: the self-overlap banner body carries {category}/{from}/{to}
    /// placeholders. They MUST be substituted via `t_m` — rendering the raw
    /// template (the original bug) left the literal `{category}-Eintrag ...`
    /// visible to the user.
    #[test]
    fn i18n_self_overlap_body_substitutes_placeholders_in_all_locales() {
        use std::collections::HashMap;

        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);

            // Sanity: the stored template still contains placeholders, otherwise
            // this test would pass vacuously.
            let raw = i18n.t(Key::AbsenceErrorSelfOverlapBody);
            assert!(
                raw.contains("{category}")
                    && raw.contains("{from}")
                    && raw.contains("{to}"),
                "template for {:?} lost its placeholders: `{}`",
                locale,
                raw
            );

            let mut values: HashMap<&str, &str> = HashMap::new();
            values.insert("category", "Urlaub");
            values.insert("from", "13.06.2026");
            values.insert("to", "20.06.2026");
            let body = i18n.t_m(Key::AbsenceErrorSelfOverlapBody, values);

            assert!(
                !body.contains('{') && !body.contains('}'),
                "unsubstituted placeholder remained for {:?}: `{}`",
                locale,
                body
            );
            assert!(
                body.contains("Urlaub")
                    && body.contains("13.06.2026")
                    && body.contains("20.06.2026"),
                "substituted values missing for {:?}: `{}`",
                locale,
                body
            );
        }
    }

    #[test]
    fn i18n_user_management_keys_present_in_all_locales() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::ColumnLinkedUser,
                Key::ColumnLinkedSalesPerson,
                Key::ColumnRoles,
                Key::ColumnType,
                Key::Unlinked,
                Key::DeleteUserConfirmTitle,
                Key::DeleteUserConfirmBody,
                // Phase 62 — Personen-Verzeichnis
                Key::ColumnUsername,
                Key::PersonKindLinked,
                Key::PersonKindSalesPersonOnly,
                Key::PersonKindUserOnly,
                Key::PersonDirectorySearchEmptyHeading,
                Key::PersonDirectorySearchEmptyBody,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn i18n_redesign_keys_present_in_all_locales() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::ShiftplanFilledOfNeed,
                Key::ShiftplanLastWeek,
                Key::ShiftplanCellAddTitle,
                Key::ShiftplanCellRemoveTitle,
                Key::ShiftplanCreateTitle,
                Key::ShiftplanEditTitle,
                Key::ShiftplanDeleteConfirmTitle,
                Key::ShiftplanDeleteConfirmBody,
                Key::ShiftplanIsPlanningLabel,
                Key::Create,
                Key::BookingLogDeletedTag,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn shiftplan_filled_of_need_substitutes_placeholders() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            let result = i18n.t_m(
                Key::ShiftplanFilledOfNeed,
                [("filled", "2"), ("need", "3")].into(),
            );
            assert!(
                result.contains('2'),
                "missing filled `2` in {:?}: got `{}`",
                locale,
                result
            );
            assert!(
                result.contains('3'),
                "missing need `3` in {:?}: got `{}`",
                locale,
                result
            );
        }
    }

    /// WST-05 / D-39-09: proves the 4×3 matrix — every one of the four
    /// WeekStatus labels resolves to a non-empty, non-"??" string in de/en/cs.
    /// Also covers the error + aria-label keys.
    #[test]
    fn i18n_week_status_keys_present_in_all_locales() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::WeekStatusUnset,
                Key::WeekStatusInPlanning,
                Key::WeekStatusPlanned,
                Key::WeekStatusLocked,
                Key::WeekStatusSetError,
                Key::WeekStatusChangeAriaLabel,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    /// RPT-03 (Phase 47): proves the nine new weekday-attendance keys
    /// (7 short weekday labels + tooltip + empty-state) resolve to a
    /// non-empty, non-"??" string in de/en/cs. Also asserts that the seven
    /// short weekday labels within a locale are DISTINCT (no duplicates).
    #[test]
    fn phase_47_weekday_i18n_presence() {
        use std::collections::HashSet;

        let weekday_keys = [
            Key::WeekdayShortMon,
            Key::WeekdayShortTue,
            Key::WeekdayShortWed,
            Key::WeekdayShortThu,
            Key::WeekdayShortFri,
            Key::WeekdayShortSat,
            Key::WeekdayShortSun,
        ];
        let meta_keys = [Key::WeekdayAttendanceTooltip, Key::WeekdayAttendanceEmpty];

        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);

            for key in weekday_keys.iter().chain(meta_keys.iter()) {
                let value = i18n.t(*key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }

            let mut set: HashSet<String> = HashSet::new();
            for key in weekday_keys.iter() {
                set.insert(i18n.t(*key).as_ref().to_string());
            }
            assert_eq!(
                set.len(),
                7,
                "weekday short labels must be DISTINCT within {:?}, got {:?}",
                locale,
                set
            );
        }
    }

    /// Pitfall-2 guard: ensures the de.rs block routes German copy (not English)
    /// through `generate(Locale::De)` for the four status labels.
    /// Phase 56-05: every F4 voluntary-rebooking admin-card key has a
    /// non-empty, non-"??" translation in all three locales (guards against a
    /// missing add_text in any locale + the Locale::En/De swap bug).
    #[test]
    fn i18n_voluntary_rebooking_keys_present_in_all_locales() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::SettingsVoluntaryRebookingTitle,
                Key::SettingsVoluntaryRebookingHelp,
                Key::SettingsVoluntaryRebookingActiveFromLabel,
                Key::SettingsVoluntaryRebookingActiveFromUnsetHint,
                Key::SettingsVoluntaryRebookingBackfillTitle,
                Key::SettingsVoluntaryRebookingFromWeekLabel,
                Key::SettingsVoluntaryRebookingFromWeekPlaceholder,
                Key::SettingsVoluntaryRebookingDryRun,
                Key::SettingsVoluntaryRebookingApply,
                Key::SettingsVoluntaryRebookingColPerson,
                Key::SettingsVoluntaryRebookingColWeek,
                Key::SettingsVoluntaryRebookingColIst,
                Key::SettingsVoluntaryRebookingColSoll,
                Key::SettingsVoluntaryRebookingColCommitted,
                Key::SettingsVoluntaryRebookingColExcess,
                Key::SettingsVoluntaryRebookingColWouldBook,
                Key::SettingsVoluntaryRebookingColSkipped,
                Key::SettingsVoluntaryRebookingPreviewSummary,
                Key::SettingsVoluntaryRebookingPreviewEmpty,
                Key::SettingsVoluntaryRebookingRunning,
                Key::SettingsVoluntaryRebookingError,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    /// Pitfall-2 guard: the de.rs block routes German copy (not English) for the
    /// F4 card title + activation-date label.
    #[test]
    fn i18n_voluntary_rebooking_keys_match_german_reference() {
        let de = generate(Locale::De);
        assert_eq!(
            de.t(Key::SettingsVoluntaryRebookingTitle).as_ref(),
            "Automatische Freiwilligen-Umbuchung"
        );
        assert_eq!(
            de.t(Key::SettingsVoluntaryRebookingApply).as_ref(),
            "Anwenden"
        );
    }

    #[test]
    fn i18n_week_status_labels_match_german_reference() {
        let de = generate(Locale::De);
        assert_eq!(de.t(Key::WeekStatusUnset).as_ref(), "Kein");
        assert_eq!(de.t(Key::WeekStatusInPlanning).as_ref(), "In Planung");
        assert_eq!(de.t(Key::WeekStatusPlanned).as_ref(), "Geplant");
        assert_eq!(de.t(Key::WeekStatusLocked).as_ref(), "Gesperrt");
    }

    #[test]
    fn i18n_absence_keys_present_in_all_locales() {
        // Locks the contract: every absence-domain key has a translation in
        // every locale and never falls back to "??". This is the primary
        // safety net against the historical Locale::En-instead-of-Locale::De
        // bug (Pitfall 2 / 08-RESEARCH.md).
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::AbsencePageTitle,
                Key::AbsencePageSubtitle,
                Key::AbsenceMenuLabel,
                Key::AbsenceNewBtn,
                Key::AbsenceCategoryVacation,
                Key::AbsenceCategorySickLeave,
                Key::AbsenceCategoryUnpaidLeave,
                Key::AbsenceStatusActive,
                Key::AbsenceStatusPlanned,
                Key::AbsenceStatusFinished,
                Key::AbsenceErrorRangeInverted,
                Key::AbsenceErrorSelfOverlapHeader,
                Key::AbsenceErrorVersionConflictHeader,
                Key::VacationCardSelfTitle,
                Key::VacationStatContract,
                Key::VacationStatCarryover,
                Key::VacationStatUsed,
                Key::VacationStatPending,
                Key::VacationStatRemaining,
                Key::VacationOffsetComputedLabel,
                Key::VacationOffsetLabel,
                Key::AbsenceDeleteConfirmTitle,
                Key::AbsenceWarningAcknowledgeBtn,
                Key::AbsenceFilterShowPast,
                Key::AbsenceGroupEmployees,
                Key::AbsenceGroupVolunteers,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn i18n_absence_keys_match_german_reference() {
        // Pitfall-2 guard: ensures the de.rs block uses Locale::De (and not
        // accidentally Locale::En, which would still type-check but route
        // English copy through `generate(Locale::De)`).
        let i18n = generate(Locale::De);
        assert_eq!(i18n.t(Key::AbsencePageTitle).as_ref(), "Abwesenheiten");
        assert_eq!(i18n.t(Key::AbsenceCategoryVacation).as_ref(), "Urlaub");
        assert_eq!(i18n.t(Key::AbsenceCategorySickLeave).as_ref(), "Krankheit");
        assert_eq!(
            i18n.t(Key::AbsenceCategoryUnpaidLeave).as_ref(),
            "Unbezahlt"
        );
        assert_eq!(i18n.t(Key::AbsenceStatusActive).as_ref(), "Aktiv");
    }

    #[test]
    fn i18n_absence_keys_match_english_reference() {
        let i18n = generate(Locale::En);
        assert_eq!(i18n.t(Key::AbsencePageTitle).as_ref(), "Absences");
        assert_eq!(i18n.t(Key::AbsenceCategoryVacation).as_ref(), "Vacation");
        assert_eq!(i18n.t(Key::AbsenceCategorySickLeave).as_ref(), "Sick leave");
        assert_eq!(i18n.t(Key::AbsenceStatusActive).as_ref(), "Active");
    }

    #[test]
    fn i18n_absence_keys_match_czech_reference() {
        let i18n = generate(Locale::Cs);
        assert_eq!(i18n.t(Key::AbsencePageTitle).as_ref(), "Nepřítomnosti");
        assert_eq!(i18n.t(Key::AbsenceCategoryVacation).as_ref(), "Dovolená");
        assert_eq!(i18n.t(Key::AbsenceCategorySickLeave).as_ref(), "Nemoc");
        assert_eq!(i18n.t(Key::AbsenceStatusActive).as_ref(), "Aktivní");
    }

    #[test]
    fn i18n_committed_keys_match_german_reference() {
        // Phase-16 D-02/CVC-08 guard: pins the De copy for the committed token +
        // three-band header, and protects against the Locale::De/Locale::En swap bug.
        // Phase 54-08 Gap G2 i18n unification: Freiwillig -> Ehrenamt.
        let i18n = generate(Locale::De);
        assert_eq!(i18n.t(Key::Committed).as_ref(), "Ehrenamt zugesagt");
        assert_eq!(
            i18n.t(Key::PaidCommittedVolunteer).as_ref(),
            "Bezahlt / Ehrenamt zugesagt / Ehrenamt"
        );
    }

    #[test]
    fn i18n_committed_keys_match_english_reference() {
        // Phase 54-08 Gap G2 i18n unification: Volunteer -> Voluntary.
        let i18n = generate(Locale::En);
        assert_eq!(i18n.t(Key::Committed).as_ref(), "Voluntary committed");
        assert_eq!(
            i18n.t(Key::PaidCommittedVolunteer).as_ref(),
            "Paid / Voluntary committed / Voluntary"
        );
    }

    #[test]
    fn i18n_committed_keys_match_czech_reference() {
        let i18n = generate(Locale::Cs);
        assert_eq!(i18n.t(Key::Committed).as_ref(), "Dobrovolně přislíbeno");
        assert_eq!(
            i18n.t(Key::PaidCommittedVolunteer).as_ref(),
            "Placené / Dobrovolně přislíbeno / Dobrovolné"
        );
    }

    #[test]
    fn i18n_czech_closes_volunteer_and_paid_volunteer_gaps() {
        // Pre-existing cs.rs gaps (verified absent at HEAD) closed by Phase 16 Plan 03.
        let i18n = generate(Locale::Cs);
        assert_eq!(i18n.t(Key::Volunteer).as_ref(), "Dobrovolné");
        assert_eq!(i18n.t(Key::PaidVolunteer).as_ref(), "Placené / Dobrovolné");
    }

    // ===== Phase 17 Plan 03 — CommittedVoluntaryLabel + EmployeesShowAll Per-Locale Tests =====

    #[test]
    fn i18n_phase17_keys_match_german_reference() {
        // Pitfall-6 guard: ensures de.rs uses Locale::De (not accidentally Locale::En).
        // Phase 54-08 Gap G2 i18n unification: Freiwillige Zusage -> Ehrenamt-Zusage.
        let i18n = generate(Locale::De);
        assert_eq!(
            i18n.t(Key::CommittedVoluntaryLabel).as_ref(),
            "Ehrenamt-Zusage (h)"
        );
        assert_eq!(i18n.t(Key::EmployeesShowAll).as_ref(), "alle");
    }

    #[test]
    fn i18n_phase17_keys_match_english_reference() {
        // Phase 54-08 Gap G2 i18n unification: capitalization normalized
        // ("Voluntary Commitment" -> "Voluntary commitment") per user request.
        let i18n = generate(Locale::En);
        assert_eq!(
            i18n.t(Key::CommittedVoluntaryLabel).as_ref(),
            "Voluntary commitment (h)"
        );
        assert_eq!(i18n.t(Key::EmployeesShowAll).as_ref(), "all");
    }

    #[test]
    fn i18n_phase17_keys_match_czech_reference() {
        // Pitfall-6 guard: ensures cs.rs uses Locale::Cs (not accidentally Locale::En).
        let i18n = generate(Locale::Cs);
        assert_eq!(
            i18n.t(Key::CommittedVoluntaryLabel).as_ref(),
            "Dobrovolný závazek (h)"
        );
        assert_eq!(i18n.t(Key::EmployeesShowAll).as_ref(), "vše");
    }

    #[test]
    fn shiftplan_delete_confirm_body_interpolates_name() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            let result = i18n.t_m(
                Key::ShiftplanDeleteConfirmBody,
                [("name", "Hauptplan")].into(),
            );
            assert!(
                result.contains("Hauptplan"),
                "missing interpolated name in {:?}: got `{}`",
                locale,
                result
            );
        }
    }

    // ===== Phase 8.3 — Halbtag-Support i18n Tests =====

    #[test]
    fn i18n_absence_day_fraction_keys_present_in_all_locales() {
        // FUI-A-09 — alle 3 Locales (De / En / Cs) müssen alle 6 Absence-
        // Halbtag-Keys decken (non-empty + ≠ "??").
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::AbsenceFieldDayFraction,
                Key::AbsenceDayFractionFull,
                Key::AbsenceDayFractionHalf,
                Key::AbsenceFieldDayFractionFullHint,
                Key::AbsenceFieldDayFractionHalfHint,
                Key::AbsencePreviewFooterHalfDay,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn i18n_absence_day_fraction_match_german_reference() {
        // Pitfall-2 guard: ensures the de.rs block uses Locale::De
        // (not accidentally Locale::En, which would still type-check but
        // route English copy through generate(Locale::De)). Pattern aus
        // Plan 08-04 D-26.
        let i18n = generate(Locale::De);
        assert_eq!(i18n.t(Key::AbsenceFieldDayFraction).as_ref(), "Tageshälfte");
        assert_eq!(i18n.t(Key::AbsenceDayFractionFull).as_ref(), "Ganztag");
        assert_eq!(i18n.t(Key::AbsenceDayFractionHalf).as_ref(), "Halber Tag");
        assert_eq!(
            i18n.t(Key::AbsenceFieldDayFractionFullHint).as_ref(),
            "Verbraucht den vollen Vertrags-Stundensatz pro Tag."
        );
        assert_eq!(
            i18n.t(Key::AbsenceFieldDayFractionHalfHint).as_ref(),
            "Verbraucht 0,5 Urlaubstage pro Tag im Bereich."
        );
        assert_eq!(
            i18n.t(Key::AbsencePreviewFooterHalfDay).as_ref(),
            "Bei Halbtag: angezeigte Stunden sind bereits halbiert."
        );
    }

    #[test]
    fn i18n_absence_day_fraction_match_english_reference() {
        let i18n = generate(Locale::En);
        assert_eq!(i18n.t(Key::AbsenceFieldDayFraction).as_ref(), "Day fraction");
        assert_eq!(i18n.t(Key::AbsenceDayFractionFull).as_ref(), "Full day");
        assert_eq!(i18n.t(Key::AbsenceDayFractionHalf).as_ref(), "Half day");
        assert_eq!(
            i18n.t(Key::AbsenceFieldDayFractionFullHint).as_ref(),
            "Uses the full contract-hours rate per day."
        );
        assert_eq!(
            i18n.t(Key::AbsenceFieldDayFractionHalfHint).as_ref(),
            "Uses 0.5 vacation days per day in the range."
        );
        assert_eq!(
            i18n.t(Key::AbsencePreviewFooterHalfDay).as_ref(),
            "Half-day: shown hours are already halved."
        );
    }

    #[test]
    fn i18n_absence_day_fraction_match_czech_reference() {
        let i18n = generate(Locale::Cs);
        assert_eq!(i18n.t(Key::AbsenceFieldDayFraction).as_ref(), "Část dne");
        assert_eq!(i18n.t(Key::AbsenceDayFractionFull).as_ref(), "Celý den");
        assert_eq!(i18n.t(Key::AbsenceDayFractionHalf).as_ref(), "Půl dne");
        assert_eq!(
            i18n.t(Key::AbsenceFieldDayFractionFullHint).as_ref(),
            "Spotřebovává plnou smluvní sazbu za každý den."
        );
        assert_eq!(
            i18n.t(Key::AbsenceFieldDayFractionHalfHint).as_ref(),
            "Spotřebovává 0,5 dne dovolené za každý den v období."
        );
        assert_eq!(
            i18n.t(Key::AbsencePreviewFooterHalfDay).as_ref(),
            "Půldenní: zobrazené hodiny jsou již vydělené dvěma."
        );
    }

    // ===== Phase 8.5 Plan 06 — Stundenbasierte Marker i18n Tests =====

    #[test]
    fn i18n_absence_hourly_marker_keys_present_in_all_locales() {
        // Locks the contract: every hourly-marker key has a translation in all
        // three locales and never falls back to "??".
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::AbsenceHourlyBadge,
                Key::AbsenceEditHoursAction,
                Key::AbsenceConvertToRangeAction,
                Key::AbsenceHourlyAmountLabel,
                Key::AbsenceHourlyWarnIndicator,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn i18n_absence_hourly_marker_match_german_reference() {
        // Pitfall-2 guard: ensures de.rs uses Locale::De (not Locale::En).
        let i18n = generate(Locale::De);
        assert_eq!(i18n.t(Key::AbsenceHourlyBadge).as_ref(), "stundenbasiert");
        assert_eq!(
            i18n.t(Key::AbsenceEditHoursAction).as_ref(),
            "Stunden bearbeiten"
        );
        assert_eq!(
            i18n.t(Key::AbsenceConvertToRangeAction).as_ref(),
            "In Zeitraum umwandeln"
        );
        assert_eq!(i18n.t(Key::AbsenceHourlyAmountLabel).as_ref(), "Std.");
    }

    #[test]
    fn i18n_absence_hourly_marker_match_english_reference() {
        let i18n = generate(Locale::En);
        assert_eq!(i18n.t(Key::AbsenceHourlyBadge).as_ref(), "hours-based");
        assert_eq!(
            i18n.t(Key::AbsenceEditHoursAction).as_ref(),
            "Edit hours"
        );
        assert_eq!(
            i18n.t(Key::AbsenceConvertToRangeAction).as_ref(),
            "Convert to range"
        );
        assert_eq!(i18n.t(Key::AbsenceHourlyAmountLabel).as_ref(), "hrs");
    }

    #[test]
    fn i18n_absence_hourly_marker_match_czech_reference() {
        let i18n = generate(Locale::Cs);
        assert_eq!(
            i18n.t(Key::AbsenceHourlyBadge).as_ref(),
            "hodinové záznamy"
        );
        assert_eq!(
            i18n.t(Key::AbsenceEditHoursAction).as_ref(),
            "Upravit hodiny"
        );
        assert_eq!(
            i18n.t(Key::AbsenceConvertToRangeAction).as_ref(),
            "Převést na rozsah"
        );
        assert_eq!(i18n.t(Key::AbsenceHourlyAmountLabel).as_ref(), "hod.");
    }

    // ===== Phase 8.5 Plan 07 — Soft-Migration-Hinweis i18n Tests =====

    #[test]
    fn i18n_extra_hours_absence_hint_keys_present_in_all_locales() {
        // Locks the contract: both hint keys have a translation in all three
        // locales and never fall back to "??". Primary guard against Pitfall 2.
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [Key::ExtraHoursAbsenceHint, Key::ExtraHoursAbsenceHintLink] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn i18n_extra_hours_absence_hint_match_german_reference() {
        // Pitfall-2 guard: ensures de.rs uses Locale::De (not accidentally Locale::En).
        let i18n = generate(Locale::De);
        assert_eq!(
            i18n.t(Key::ExtraHoursAbsenceHint).as_ref(),
            "Für ganze Urlaubs-/Abwesenheits-Zeiträume nutze bitte die Abwesenheits-Maske."
        );
        assert_eq!(
            i18n.t(Key::ExtraHoursAbsenceHintLink).as_ref(),
            "Zu Abwesenheiten"
        );
    }

    #[test]
    fn i18n_extra_hours_absence_hint_match_english_reference() {
        let i18n = generate(Locale::En);
        assert_eq!(
            i18n.t(Key::ExtraHoursAbsenceHint).as_ref(),
            "For full vacation or absence periods, please use the absences form."
        );
        assert_eq!(
            i18n.t(Key::ExtraHoursAbsenceHintLink).as_ref(),
            "Go to absences"
        );
    }

    #[test]
    fn i18n_extra_hours_absence_hint_match_czech_reference() {
        let i18n = generate(Locale::Cs);
        assert_eq!(
            i18n.t(Key::ExtraHoursAbsenceHint).as_ref(),
            "Pro celé dovolené nebo nepřítomnosti prosím použij masku nepřítomností."
        );
        assert_eq!(
            i18n.t(Key::ExtraHoursAbsenceHintLink).as_ref(),
            "Na nepřítomnosti"
        );
    }

    // ===== Phase 9 — Booking-Warning i18n Tests =====

    #[test]
    fn i18n_booking_warning_keys_present_in_all_locales() {
        // Locks the contract: every booking-warning key has a translation in
        // every locale and never falls back to "??". Primary guard against
        // Pitfall 1 (Locale::En-instead-of-Locale::De in de.rs).
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::BookingWarningDialogHeaderSingular,
                Key::BookingWarningDialogHeaderPlural,
                Key::BookingWarningDismiss,
                Key::BookingWarningOnAbsenceDay,
                Key::BookingWarningOnUnavailableDay,
                Key::BookingWarningPaidLimitExceeded,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn i18n_slot_paid_capacity_keys_present_in_all_locales() {
        // Phase 23 (D-23-06): every slot paid-capacity editor key has a
        // translation in every locale and never falls back to "??".
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::MaxPaidEmployeesLabel,
                Key::MaxPaidEmployeesHint,
                Key::MaxPaidEmployeesOverageHint,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn i18n_booking_warning_keys_match_german_reference() {
        // Pitfall-1 guard: de.rs must use Locale::De, not Locale::En.
        // Also guards against dropping the {person} placeholder back to a
        // hardcoded "Mitarbeiter".
        let i18n = generate(Locale::De);
        assert_eq!(
            i18n.t(Key::BookingWarningDismiss).as_ref(),
            "Hinweis schließen"
        );
        assert_eq!(
            i18n.t(Key::BookingWarningDialogHeaderSingular).as_ref(),
            "Hinweis · 1 Konflikt"
        );
        // Guard: {person} placeholder must be present in BookingWarningOnAbsenceDay
        let on_absence_day = i18n.t(Key::BookingWarningOnAbsenceDay);
        assert!(
            on_absence_day.as_ref().contains("{person}"),
            "BookingWarningOnAbsenceDay de.rs must contain {{person}} placeholder, got: `{}`",
            on_absence_day
        );
    }

    /// Guard against reintroduction of the removed Copy-Week frontend dead code (D-06).
    /// If any of these symbols reappear in the frontend sources, this test fails immediately.
    #[test]
    fn no_copy_week_in_frontend_source() {
        // Symbols are split to avoid self-matching in the source text of this test
        let copy_from_prev = ["Copy", "FromPreviousWeek"].concat();
        let copy_from_prev_fn = ["copy", "_from_previous_week"].concat();
        let copy_week_fn = ["fn ", "copy_week"].concat();
        let take_last_week_key = ["Shiftplan", "TakeLastWeek"].concat();

        let shiftplan = include_str!("../page/shiftplan.rs");
        let api = include_str!("../api.rs");
        let loader = include_str!("../loader.rs");
        // Only check the non-test part of mod.rs
        let full_modrs = include_str!("mod.rs");
        let modrs = full_modrs
            .split("#[cfg(test)]")
            .next()
            .unwrap_or(full_modrs);

        assert!(
            !shiftplan.contains(&copy_from_prev),
            "dead copy-week action variant must not exist in shiftplan.rs"
        );
        assert!(
            !loader.contains(&copy_from_prev_fn),
            "dead copy-week loader fn must not exist"
        );
        assert!(
            !api.contains(&copy_week_fn),
            "dead copy-week api fn must not exist"
        );
        assert!(
            !modrs.contains(&take_last_week_key),
            "dead i18n key for copy-week must not exist in non-test section of mod.rs"
        );
    }

    #[test]
    fn i18n_phase24_keys_present_in_all_locales() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::SettingsPaidLimitToggleLabel,
                Key::SettingsPaidLimitToggleDescription,
                Key::SettingsPaidLimitToggleOn,
                Key::SettingsPaidLimitToggleOff,
                Key::SettingsSaved,
                Key::SettingsSaveError,
                Key::ShiftplanPaidOverageSectionHeader,
                Key::ShiftplanPaidOverageRow,
                Key::BookingBlockedPaidLimit,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn i18n_phase25_keys_present_in_all_locales() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::SettingsHolidayAutoCreditLabel,
                Key::SettingsHolidayAutoCreditDescription,
                Key::SettingsHolidayAutoCreditSave,
                Key::SettingsHolidayAutoCreditClear,
                Key::SettingsHolidayAutoCreditUnsetHint,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn i18n_phase51_shortday_clipping_keys_present_in_all_locales() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::SettingsShortdayClippingLabel,
                Key::SettingsShortdayClippingDescription,
                Key::SettingsShortdayClippingUnsetHint,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn i18n_phase26_keys_present_in_all_locales() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::NavToMyAbsences,
                Key::NavToEmployeeAbsences,
                Key::NavToMyTimeAccount,
                Key::NavToEmployeeReport,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    // ===== Phase 32 — Impersonation i18n Tests =====

    #[test]
    fn i18n_impersonation_keys_present_in_all_locales() {
        // D-32-08: all four impersonation keys must be non-empty and non-"??" in
        // every locale (en, de, cs).  Primary guard against Pitfall 2.
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::ImpersonateActAs,
                Key::ImpersonateBanner,
                Key::ImpersonateStop,
                Key::ImpersonateP10Hint,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    #[test]
    fn i18n_impersonation_banner_carries_user_placeholder() {
        // The ImpersonateBanner key MUST contain the `{user}` placeholder so
        // the banner component can substitute the impersonated username.
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            let template = i18n.t(Key::ImpersonateBanner);
            assert!(
                template.contains("{user}"),
                "ImpersonateBanner for {:?} must contain {{user}} placeholder, got: `{}`",
                locale,
                template
            );
        }
    }

    #[test]
    fn i18n_impersonation_keys_match_german_reference() {
        // Pitfall-2 guard: pins the De copy so a locale-swap bug fails fast.
        // Phase 46 (IMP-05): pins the shipped 🥸-De-Copy; test aligned to de.rs, not vice versa.
        let i18n = generate(Locale::De);
        assert_eq!(i18n.t(Key::ImpersonateActAs).as_ref(), "🥸 Agieren");
        assert_eq!(
            i18n.t(Key::ImpersonateBanner).as_ref(),
            "Du agierst als {user}."
        );
        assert_eq!(
            i18n.t(Key::ImpersonateStop).as_ref(),
            "Impersonation beenden"
        );
    }

    // ===== Phase 37, Plan 02 — Contract-modal help-text i18n tests =====

    /// D-06/D-10: German verbatim resolution for every new *Help key.
    /// These guards fail fast if any add_text is missing or misspelled.
    #[test]
    fn i18n_contract_help_keys_match_german_reference() {
        let de = generate(Locale::De);
        assert_eq!(
            de.t(Key::WorkdaysHelp).as_ref(),
            "Die Tage, an denen die Person in der Regel arbeitet."
        );
        assert_eq!(
            de.t(Key::ExpectedHoursPerWeekHelp).as_ref(),
            "Wie viele Sollstunden pro Woche."
        );
        assert_eq!(
            de.t(Key::DaysPerWeekHelp).as_ref(),
            "An wie vielen Tagen die Person in der Regel reinkommt."
        );
        assert_eq!(
            de.t(Key::VacationEntitlementsPerYearHelp).as_ref(),
            "Der gesamte Jahresurlaub laut Vertrag im Jahr."
        );
        assert_eq!(
            de.t(Key::DynamicHourHelp).as_ref(),
            "Das Soll entspricht immer den geleisteten Stunden \u{2014} ideal, wenn die Person nach Stunden bezahlt wird."
        );
        // Phase 54-08 Gap G2 i18n unification: freiwillige -> Ehrenamt-.
        assert_eq!(
            de.t(Key::CommittedVoluntaryHelp).as_ref(),
            "Zugesagte Ehrenamt-Stunden."
        );
    }

    /// D-10 locale-coverage guard: en and cs must be non-empty and differ from
    /// the German copy, so a forgotten add_text cannot silently fall back.
    #[test]
    fn i18n_contract_help_keys_present_in_en_and_cs() {
        let de = generate(Locale::De);
        for locale in [Locale::En, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::WorkdaysHelp,
                Key::ExpectedHoursPerWeekHelp,
                Key::DaysPerWeekHelp,
                Key::VacationEntitlementsPerYearHelp,
                Key::DynamicHourHelp,
                Key::CommittedVoluntaryHelp,
            ] {
                let value = i18n.t(key);
                let de_value = de.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
                assert_ne!(
                    value.as_ref(),
                    de_value.as_ref(),
                    "locale {:?} for {:?} silently falls back to German: `{}`",
                    locale,
                    key,
                    value
                );
            }
        }
    }

    /// Phase 48-05 (EXP-02 / EXP-03): presence-test for the new PDF-export
    /// admin-card keys. Every one of the 19 new keys must resolve to a
    /// non-empty, non-"??" string in de / en / cs — otherwise the admin
    /// UI card falls back to `??`, which the plan explicitly forbids.
    #[test]
    fn i18n_phase48_pdf_export_keys_present_in_all_locales() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::SettingsPdfExportTitle,
                Key::SettingsPdfExportHelp,
                Key::SettingsPdfExportEnabled,
                Key::SettingsPdfExportUrl,
                Key::SettingsPdfExportUser,
                Key::SettingsPdfExportToken,
                Key::SettingsPdfExportTokenPlaceholder,
                Key::SettingsPdfExportTargetFolder,
                Key::SettingsPdfExportWeeksHorizon,
                Key::SettingsPdfExportCronSchedule,
                Key::SettingsPdfExportSave,
                Key::SettingsPdfExportSaveSuccess,
                Key::SettingsPdfExportSaveError,
                Key::SettingsPdfExportTriggerNow,
                Key::SettingsPdfExportTriggerNowSuccess,
                Key::SettingsPdfExportTriggerNowError,
                Key::SettingsPdfExportLastSuccess,
                Key::SettingsPdfExportLastError,
                Key::SettingsPdfExportStatusEmpty,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    /// Pitfall-2 guard: pins the shipped De copy so a Locale::En-instead-of-Locale::De
    /// swap in de.rs fails immediately (see plan's D-48-UI-I18N reference copy).
    #[test]
    fn i18n_phase48_pdf_export_keys_match_german_reference() {
        let de = generate(Locale::De);
        assert_eq!(
            de.t(Key::SettingsPdfExportTitle).as_ref(),
            "PDF-Export nach Nextcloud"
        );
        assert_eq!(
            de.t(Key::SettingsPdfExportEnabled).as_ref(),
            "Export aktiviert"
        );
        assert_eq!(
            de.t(Key::SettingsPdfExportTokenPlaceholder).as_ref(),
            "(unverändert, hier neues Token eintippen)"
        );
        assert_eq!(
            de.t(Key::SettingsPdfExportLastSuccess).as_ref(),
            "Letzter Erfolg:"
        );
        assert_eq!(
            de.t(Key::SettingsPdfExportLastError).as_ref(),
            "Letzter Fehler:"
        );
        assert_eq!(
            de.t(Key::SettingsPdfExportStatusEmpty).as_ref(),
            "Kein Lauf bisher"
        );
    }

    #[test]
    fn i18n_slot_edit_mode_keys_present_in_all_locales() {
        // Phase 35 (D-35-02): every slot edit mode key has a translation in
        // every locale and never falls back to "??". The hint key must also
        // carry {week} and {year} interpolation tokens.
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                Key::SlotEditModeScopeLabel,
                Key::SlotEditModeFromThisWeek,
                Key::SlotEditModeThisWeekOnly,
                Key::SlotEditModeThisWeekOnlyHint,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
            // Hint must carry both interpolation placeholders
            let hint = i18n.t(Key::SlotEditModeThisWeekOnlyHint);
            assert!(
                hint.contains("{week}"),
                "SlotEditModeThisWeekOnlyHint for {:?} must contain {{week}}, got: `{}`",
                locale,
                hint
            );
            assert!(
                hint.contains("{year}"),
                "SlotEditModeThisWeekOnlyHint for {:?} must contain {{year}}, got: `{}`",
                locale,
                hint
            );
        }
    }

    // ===== Phase 55 — Rebooking / HR-Alert i18n presence gate =====

    /// Phase 55 (REB-MANUAL / HR-ALERT): proves all 27 new rebooking keys
    /// resolve to a non-empty, non-"??" string in de/en/cs. This is the
    /// hard i18n presence gate for the copywriting contract (55-UI-SPEC.md).
    #[test]
    fn i18n_rebooking_keys_present_in_all_locales() {
        let keys = [
            // Banner (2)
            Key::RebookingAlertBannerText,
            Key::RebookingAlertBannerAction,
            // Suggestion-Modal (10)
            Key::RebookingSuggestionModalTitle,
            Key::RebookingColIst,
            Key::RebookingColDann,
            Key::RebookingRowBalance,
            Key::RebookingRowVoluntaryIst,
            Key::RebookingRowVoluntarySoll,
            Key::RebookingRowVoluntaryDelta,
            Key::RebookingProposedHours,
            Key::RebookingApprove,
            Key::RebookingReject,
            // Manual-Modal (11)
            Key::ManualRebookingModalTitle,
            Key::RebookingManualTrigger,
            Key::RebookingDirectionLabel,
            Key::RebookingDirectionVolunteerToExtra,
            Key::RebookingDirectionExtraToVolunteer,
            Key::RebookingAmountLabel,
            Key::RebookingWeekLabel,
            Key::RebookingYearLabel,
            Key::RebookingPreview,
            Key::RebookingManualSubmit,
            Key::RebookingCancel,
            // Fehler / Zustaende (4)
            Key::RebookingErrorSlotTaken,
            Key::RebookingErrorAmount,
            Key::RebookingErrorGeneric,
            Key::RebookingSuggestionEmpty,
        ];
        assert_eq!(keys.len(), 27, "expected exactly 27 rebooking keys");

        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in keys {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    /// Placeholder-guard: the interpolated rebooking templates keep their
    /// placeholders so the components can substitute them at render time.
    #[test]
    fn i18n_rebooking_templates_carry_placeholders() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);

            let banner = i18n.t(Key::RebookingAlertBannerText);
            assert!(
                banner.contains("{balance}") && banner.contains("{voluntary}"),
                "RebookingAlertBannerText for {:?} lost placeholders: `{}`",
                locale,
                banner
            );

            let proposed = i18n.t(Key::RebookingProposedHours);
            assert!(
                proposed.contains("{hours}"),
                "RebookingProposedHours for {:?} lost {{hours}}: `{}`",
                locale,
                proposed
            );

            let preview = i18n.t(Key::RebookingPreview);
            for ph in ["{direction}", "{hours}", "{week}", "{year}"] {
                assert!(
                    preview.contains(ph),
                    "RebookingPreview for {:?} lost {}: `{}`",
                    locale,
                    ph,
                    preview
                );
            }
        }
    }

    /// Phase 63 (PADM-02/03/04/05/07): jeder Text der Personen-Detailansicht,
    /// des Anlege-Dialogs, des Kandidaten-Pickers und der drei Bestaetigungen
    /// existiert in allen drei Sprachen. Faellt aus, sobald ein Key in einer
    /// Locale-Datei fehlt (dann liefert `t` den Platzhalter `??`).
    #[test]
    fn i18n_person_detail_keys_present_in_all_locales() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [
                // Seitenrahmen
                Key::PersonDetailLinkedNote,
                Key::PersonDetailNotFound,
                // Anlege-Dialog
                Key::CreatePersonEntry,
                Key::CreatePersonEntryDisplayName,
                Key::CreatePersonEntryWantsLogin,
                Key::CreatePersonEntryWantsSalesPerson,
                Key::CreatePersonEntryValidationHint,
                Key::CreatePersonEntrySubmit,
                // Facet-Add
                Key::AddLoginToEntry,
                Key::AddSalesPersonToEntry,
                // Missing-Facet-Karte
                Key::MissingLoginHeading,
                Key::MissingLoginBody,
                Key::MissingSalesPersonHeading,
                Key::MissingSalesPersonBody,
                // Kandidaten-Picker
                Key::LinkExistingUser,
                Key::LinkExistingSalesPerson,
                Key::CandidatePickerEmptyUser,
                Key::CandidatePickerEmptySalesPerson,
                Key::LinkCandidateConfirm,
                Key::PersonLinkConflict,
                // Verknuepfung loesen
                Key::UnlinkAction,
                Key::UnlinkConfirmTitle,
                Key::UnlinkConfirmBody,
                // Login loeschen
                Key::DeleteLoginAction,
                Key::DeleteLoginConfirmTitle,
                Key::DeleteLoginConfirmBody,
                // Verkaeufer loeschen
                Key::DeleteSalesPersonAction,
                Key::DeleteSalesPersonConfirmTitle,
                Key::DeleteSalesPersonConfirmBody,
                Key::DeleteSalesPersonConfirmHint,
                // Gemeinsame Zusaetze
                Key::DeleteConfirmIrreversible,
                Key::DeleteConfirmLastFacet,
            ] {
                let value = i18n.t(key);
                assert!(
                    !value.is_empty() && value.as_ref() != "??",
                    "missing translation for {:?} in {:?}: got `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }

    /// Placeholder-Garantie fuer die zwei parametrischen Phase-63-Texte: beide
    /// tragen `{name}` in allen drei Sprachen, damit die Laufzeit-Ersetzung
    /// greift (T-63-03-A/B).
    #[test]
    fn i18n_person_detail_templates_carry_name_placeholder() {
        for locale in [Locale::En, Locale::De, Locale::Cs] {
            let i18n = generate(locale);
            for key in [Key::UnlinkConfirmBody, Key::DeleteSalesPersonConfirmHint] {
                let value = i18n.t(key);
                assert!(
                    value.contains("{name}"),
                    "{:?} for {:?} lost {{name}}: `{}`",
                    key,
                    locale,
                    value
                );
            }
        }
    }
}
