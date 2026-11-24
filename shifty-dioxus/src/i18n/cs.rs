use super::{I18n, Key, Locale};

pub fn add_i18n_cs(i18n: &mut I18n<Key, Locale>) {
    i18n.add_locale(Locale::Cs);
    i18n.add_text(Locale::Cs, Key::Home, "Domů");
    i18n.add_text(Locale::Cs, Key::About, "O aplikaci");

    // Add weekdays
    i18n.add_text(Locale::Cs, Key::Monday, "Pondělí");
    i18n.add_text(Locale::Cs, Key::Tuesday, "Úterý");
    i18n.add_text(Locale::Cs, Key::Wednesday, "Středa");
    i18n.add_text(Locale::Cs, Key::Thursday, "Čtvrtek");
    i18n.add_text(Locale::Cs, Key::Friday, "Pátek");
    i18n.add_text(Locale::Cs, Key::Saturday, "Sobota");
    i18n.add_text(Locale::Cs, Key::Sunday, "Neděle");

    // Top bar
    i18n.add_text(Locale::Cs, Key::Shiftplan, "Plán směn");
    i18n.add_text(Locale::Cs, Key::Employees, "Zaměstnanci");
    i18n.add_text(Locale::Cs, Key::MyTime, "Moje hodiny");
    i18n.add_text(Locale::Cs, Key::YearOverview, "Roční přehled");
    i18n.add_text(Locale::Cs, Key::Logout, "Odhlásit");
    i18n.add_text(Locale::Cs, Key::TopBarYouAreLabel, "Jsi");
    i18n.add_text(Locale::Cs, Key::TopBarAdminGroupLabel, "Správa");

    // Shiftplan
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanCalendarWeek,
        "{week}/{year} - od {date}",
    );
    i18n.add_text(Locale::Cs, Key::ShiftplanEditAs, "Upravujete:");
    i18n.add_text(Locale::Cs, Key::ShiftplanYouAre, "Jste ");
    i18n.add_text(
        Locale::Cs,
        Key::ConflictBookingsHeader,
        "Neplatné rezervace",
    );
    i18n.add_text(
        Locale::Cs,
        Key::PersonalCalendarExport,
        "Export osobního kalendáře (iCal)",
    );
    i18n.add_text(Locale::Cs, Key::PdfDownload, "PDF");
    i18n.add_text(
        Locale::Cs,
        Key::UnsufficientlyBookedCalendarExport,
        "Export kalendáře nedostatečně obsazených směn (iCal)",
    );
    i18n.add_text(Locale::Cs, Key::WeekMessage, "Týdenní zpráva");
    i18n.add_text(Locale::Cs, Key::ShiftplanFilledOfNeed, "{filled}/{need}");
    i18n.add_text(Locale::Cs, Key::ShiftplanLastWeek, "Minulý týden");
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanCellAddTitle,
        "Přidat mě do tohoto slotu",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanCellRemoveTitle,
        "Odebrat mě z tohoto slotu",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanCreateTitle,
        "Vytvořit směnný plán",
    );
    i18n.add_text(Locale::Cs, Key::ShiftplanEditTitle, "Upravit směnný plán");
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanDeleteConfirmTitle,
        "Smazat směnný plán",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanDeleteConfirmBody,
        "Opravdu chcete smazat směnný plán {name}? Tuto akci nelze vrátit zpět.",
    );
    i18n.add_text(Locale::Cs, Key::ShiftplanIsPlanningLabel, "Pouze plánování");

    // Booking log
    i18n.add_text(Locale::Cs, Key::BookingLogTitle, "Protokol rezervací");
    i18n.add_text(
        Locale::Cs,
        Key::BookingLogShow,
        "Zobrazit protokol rezervací",
    );
    i18n.add_text(Locale::Cs, Key::BookingLogHide, "Skrýt protokol rezervací");
    i18n.add_text(Locale::Cs, Key::BookingLogLoading, "Načítání...");
    i18n.add_text(Locale::Cs, Key::BookingLogDay, "Den");
    i18n.add_text(Locale::Cs, Key::BookingLogName, "Jméno");
    i18n.add_text(Locale::Cs, Key::BookingLogTime, "Čas");
    i18n.add_text(Locale::Cs, Key::BookingLogCreated, "Vytvořeno");
    i18n.add_text(Locale::Cs, Key::BookingLogCreatedBy, "Vytvořil");
    i18n.add_text(Locale::Cs, Key::BookingLogDeleted, "Smazáno");
    i18n.add_text(Locale::Cs, Key::BookingLogDeletedBy, "Smazal");
    i18n.add_text(
        Locale::Cs,
        Key::BookingLogFilterName,
        "Filtrovat podle jména",
    );
    i18n.add_text(Locale::Cs, Key::BookingLogFilterDay, "Filtrovat podle dne");
    i18n.add_text(
        Locale::Cs,
        Key::BookingLogFilterStatus,
        "Filtrovat podle stavu",
    );
    i18n.add_text(
        Locale::Cs,
        Key::BookingLogFilterCreatedBy,
        "Filtrovat podle tvůrce",
    );
    i18n.add_text(Locale::Cs, Key::BookingLogFilterClear, "Vymazat filtry");
    i18n.add_text(Locale::Cs, Key::BookingLogFilterAll, "Vše");
    i18n.add_text(Locale::Cs, Key::BookingLogFilterActiveOnly, "Pouze aktivní");
    i18n.add_text(
        Locale::Cs,
        Key::BookingLogFilterDeletedOnly,
        "Pouze smazané",
    );
    i18n.add_text(Locale::Cs, Key::BookingLogDeletedTag, "Smazáno");
    i18n.add_text(
        Locale::Cs,
        Key::BookingNoInfo,
        "Žádné informace k dispozici",
    );

    // Weekly overview page
    i18n.add_text(Locale::Cs, Key::WeeklyOverviewTitle, "Týdenní přehled");
    i18n.add_text(Locale::Cs, Key::PaidVolunteer, "Placené / Dobrovolné");
    i18n.add_text(Locale::Cs, Key::Committed, "Dobrovolně přislíbeno");
    i18n.add_text(
        Locale::Cs,
        Key::PaidCommittedVolunteer,
        "Placené / Dobrovolně přislíbeno / Dobrovolné",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AvailableRequiredHours,
        "Dostupné / Požadované hodiny",
    );
    i18n.add_text(Locale::Cs, Key::MissingHours, "Rozdíl");
    i18n.add_text(Locale::Cs, Key::UnsavedChanges, "Neuložené změny");

    // Employee report
    i18n.add_text(Locale::Cs, Key::OverallHeading, "Celkový přehled");
    i18n.add_text(
        Locale::Cs,
        Key::WorkingHoursPerWeekHeading,
        "Pracovní hodiny za týden",
    );
    i18n.add_text(
        Locale::Cs,
        Key::WorkingHoursPerDayHeading,
        "Pracovní hodiny za den",
    );
    i18n.add_text(Locale::Cs, Key::WorkDetailsHeading, "Pracovní smlouvy");
    i18n.add_text(Locale::Cs, Key::ExtraHoursHeading, "Přesčasy");

    i18n.add_text(Locale::Cs, Key::Balance, "Zůstatek");
    i18n.add_text(Locale::Cs, Key::Required, "Plánováno");
    i18n.add_text(Locale::Cs, Key::Overall, "Skutečné");
    i18n.add_text(Locale::Cs, Key::CarryoverBalance, "Převod ze zůstatku");
    i18n.add_text(Locale::Cs, Key::CategoryShiftplan, "Plán směn");
    i18n.add_text(Locale::Cs, Key::CategoryExtraWork, "Přesčasy");
    i18n.add_text(Locale::Cs, Key::CategoryVacation, "Dovolená");
    i18n.add_text(Locale::Cs, Key::CategoryVacationHours, "Dovolená (hodiny)");
    i18n.add_text(Locale::Cs, Key::CategoryVacationDays, "Dovolená");
    i18n.add_text(Locale::Cs, Key::CategorySickLeave, "Nemocenská");
    i18n.add_text(Locale::Cs, Key::CategoryHolidays, "Svátky");
    i18n.add_text(Locale::Cs, Key::CategoryUnavailable, "Nedostupný");
    i18n.add_text(Locale::Cs, Key::CategoryUnpaidLeave, "Neplacené volno");
    i18n.add_text(Locale::Cs, Key::CategoryVolunteerWork, "Dobrovolnictví");
    i18n.add_text(Locale::Cs, Key::CategoryCustom, "Vlastní");

    i18n.add_text(
        Locale::Cs,
        Key::CapPlannedHoursLabel,
        "Omezit plánované hodiny na očekávané",
    );
    i18n.add_text(
        Locale::Cs,
        Key::CapPlannedHoursHelp,
        "Hodiny nad rámec očekávaných týdenních hodin se zaznamenávají jako dobrovolnictví a neovlivňují bilanci.",
    );

    i18n.add_text(Locale::Cs, Key::VacationDaysLabel, "Dny dovolené");
    i18n.add_text(
        Locale::Cs,
        Key::VacationCarryoverLabel,
        "Nevyčerpaná dovolená z minulého roku",
    );

    i18n.add_text(Locale::Cs, Key::ShowDetails, "Více");
    i18n.add_text(Locale::Cs, Key::HideDetails, "Méně");

    i18n.add_text(Locale::Cs, Key::Hours, "hodiny");
    i18n.add_text(Locale::Cs, Key::HoursShort, "hod");
    i18n.add_text(Locale::Cs, Key::Days, "dny");

    i18n.add_text(Locale::Cs, Key::AddEntry, "Přidat další hodiny");
    i18n.add_text(
        Locale::Cs,
        Key::WorkHoursDescription,
        "(pracovní hodiny, které nejsou pokryty plánem směn)",
    );
    i18n.add_text(
        Locale::Cs,
        Key::UnavailableDescription,
        "(Hodiny, které neovlivňují zůstatek hodin, ale ukážou plánovači směn, že nejste k dispozici)",
    );
    i18n.add_text(Locale::Cs, Key::ActionsLabel, "Akce");
    i18n.add_text(Locale::Cs, Key::ShowFullYearLabel, "Zobrazit celý rok");
    i18n.add_text(Locale::Cs, Key::ShowUntilNowLabel, "Zobrazit do teď");
    i18n.add_text(
        Locale::Cs,
        Key::AddWorkDetailsLabel,
        "Přidat pracovní smlouvu",
    );
    i18n.add_text(
        Locale::Cs,
        Key::CurrentWeekNote,
        "Zobrazit pouze data do aktuálního týdne.",
    );

    // Add extra hours form
    i18n.add_text(Locale::Cs, Key::AddExtraHoursFormTitle, "Přidat přesčasy");
    i18n.add_text(Locale::Cs, Key::EditExtraHoursFormTitle, "Upravit záznam");
    i18n.add_text(Locale::Cs, Key::EditExtraHourLabel, "Upravit");
    i18n.add_text(
        Locale::Cs,
        Key::ExtraHoursConflictNotice,
        "Záznam byl mezitím změněn. Data byla aktualizována. Zkuste úpravu znovu.",
    );
    i18n.add_text(Locale::Cs, Key::Category, "Kategorie");
    i18n.add_text(Locale::Cs, Key::AmountOfHours, "Počet hodin");
    i18n.add_text(Locale::Cs, Key::AmountOfDays, "Počet dní");
    i18n.add_text(Locale::Cs, Key::Description, "Popis");
    i18n.add_text(Locale::Cs, Key::When, "Kdy");
    i18n.add_text(Locale::Cs, Key::Submit, "Odeslat");
    i18n.add_text(Locale::Cs, Key::Cancel, "Zrušit");
    i18n.add_text(Locale::Cs, Key::ErrorBannerDismiss, "Zavřít chybu");

    i18n.add_text(
        Locale::Cs,
        Key::AddExtraHoursChoiceTitle,
        "Vyberte kategorii k přidání",
    );
    i18n.add_text(Locale::Cs, Key::AddVacationTitle, "Přidat dovolenou");
    i18n.add_text(Locale::Cs, Key::AddHolidaysTitle, "Přidat svátky");
    i18n.add_text(Locale::Cs, Key::AddSickLeaveTitle, "Přidat nemocenskou");

    i18n.add_text(Locale::Cs, Key::WeekLabel, "Týden");
    i18n.add_text(Locale::Cs, Key::FullWeekLabel, "Celý týden");

    // Non-prod warnings
    i18n.add_text(
        Locale::Cs,
        Key::NonProdWarning,
        "Toto je pouze testovací prostředí❗",
    );
    i18n.add_text(Locale::Cs, Key::NonProdWarningDetails,
        "Tato stránka není určena pro produkční použití. Může obsahovat chyby a data mohou být kdykoliv obnovena a ztracena bez varování.");

    // Not authenticated page
    i18n.add_text(Locale::Cs, Key::WelcomeTitle, "Vítejte v Shifty!");
    i18n.add_text(Locale::Cs, Key::PleaseLogin, "Klikněte zde pro přihlášení.");
    i18n.add_text(
        Locale::Cs,
        Key::PleaseChoose,
        "Vyberte pohled z menu v horní části stránky.",
    );

    // Employee work details form
    i18n.add_text(
        Locale::Cs,
        Key::AddWorkDetailsFormTitle,
        "Pracovní smlouva pro {name}",
    );
    i18n.add_text(Locale::Cs, Key::FromLabel, "Od");
    i18n.add_text(Locale::Cs, Key::ToLabel, "Do");
    i18n.add_text(Locale::Cs, Key::WorkdaysLabel, "Pracovní dny");
    i18n.add_text(
        Locale::Cs,
        Key::WorkdaysHelp,
        "Dny, kdy osoba obvykle pracuje.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ExpectedHoursPerWeekLabel,
        "Očekávané hodiny týdně",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ExpectedHoursPerWeekHelp,
        "Kolik cílových hodin týdně.",
    );
    i18n.add_text(Locale::Cs, Key::ExpectedHours, "Očekávané hodiny");
    i18n.add_text(Locale::Cs, Key::DaysPerWeekLabel, "Dny týdně");
    i18n.add_text(
        Locale::Cs,
        Key::DaysPerWeekHelp,
        "Kolik dní v týdnu osoba obvykle dochází.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::VacationEntitlementsPerYearLabel,
        "Dny dovolené",
    );
    i18n.add_text(
        Locale::Cs,
        Key::VacationEntitlementsPerYearHelp,
        "Celková roční dovolená podle smlouvy.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::DynamicHourHelp,
        "Cíl vždy odpovídá odpracovaným hodinám \u{2014} ideální, když je osoba placena od hodiny.",
    );
    i18n.add_text(Locale::Cs, Key::HolidaysInHoursLabel, "Svátky v hodinách");
    i18n.add_text(
        Locale::Cs,
        Key::WorkdaysInHoursLabel,
        "Pracovní dny v hodinách",
    );

    // Slot edit
    i18n.add_text(Locale::Cs, Key::SlotEditTitle, "Upravit směnu");
    i18n.add_text(Locale::Cs, Key::SlotNewTitle, "Vytvořit novou směnu");
    i18n.add_text(
        Locale::Cs,
        Key::SlotEditExplanation,
        "Tyto změny budou platné od týdne {week}/{year}. Předchozí týdny nebudou ovlivněny.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SlotEditValidUntilExplanation,
        "Změny budou použity do {date}. Směny v budoucích týdnech nebudou ovlivněny.",
    );
    i18n.add_text(Locale::Cs, Key::MinPersonsLabel, "Požadované osoby");
    i18n.add_text(Locale::Cs, Key::WeekdayLabel, "Den v týdnu");
    i18n.add_text(Locale::Cs, Key::SaveLabel, "Uložit");
    i18n.add_text(Locale::Cs, Key::CancelLabel, "Zrušit");
    i18n.add_text(
        Locale::Cs,
        Key::SlotEditSaveError,
        "Chyba při ukládání směny",
    );
    i18n.add_text(Locale::Cs, Key::SlotEditModeScopeLabel, "Rozsah platnosti");
    i18n.add_text(
        Locale::Cs,
        Key::SlotEditModeFromThisWeek,
        "Od tohoto týdne (výchozí)",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SlotEditModeThisWeekOnly,
        "Pouze tento týden",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SlotEditModeThisWeekOnlyHint,
        "Změny platí výhradně pro kalendářní týden {week}/{year}. Od následujícího týdne jsou původní hodnoty slotu automaticky obnoveny.",
    );

    // Custom extra hours management
    i18n.add_text(
        Locale::Cs,
        Key::CustomExtraHoursManagement,
        "Správa vlastních přesčasů",
    );
    i18n.add_text(Locale::Cs, Key::Name, "Název");
    i18n.add_text(Locale::Cs, Key::ModifiesBalance, "Upravuje zůstatek");
    i18n.add_text(Locale::Cs, Key::Actions, "Akce");
    i18n.add_text(Locale::Cs, Key::AddNew, "Přidat nový");
    i18n.add_text(Locale::Cs, Key::Save, "Uložit");
    i18n.add_text(Locale::Cs, Key::Edit, "Upravit");
    i18n.add_text(Locale::Cs, Key::Delete, "Smazat");
    i18n.add_text(Locale::Cs, Key::Create, "Vytvořit");
    i18n.add_text(Locale::Cs, Key::ConfirmDelete, "Potvrdit smazání");

    // Billing period management
    i18n.add_text(Locale::Cs, Key::BillingPeriods, "Fakturační období");
    i18n.add_text(
        Locale::Cs,
        Key::BillingPeriodDetails,
        "Detaily fakturačního období",
    );
    i18n.add_text(
        Locale::Cs,
        Key::CreateNewBillingPeriod,
        "➕ Vytvořit nové fakturační období",
    );
    i18n.add_text(Locale::Cs, Key::BillingPeriod, "Fakturační období");
    i18n.add_text(Locale::Cs, Key::StartDate, "Datum zahájení");
    i18n.add_text(Locale::Cs, Key::EndDate, "Datum ukončení");
    i18n.add_text(Locale::Cs, Key::CreatedAt, "Vytvořeno");
    i18n.add_text(Locale::Cs, Key::CreatedBy, "Vytvořil");
    i18n.add_text(Locale::Cs, Key::DeletedAt, "Smazáno");
    i18n.add_text(Locale::Cs, Key::DeletedBy, "Smazal");
    i18n.add_text(Locale::Cs, Key::Active, "Aktivní");
    i18n.add_text(Locale::Cs, Key::Deleted, "Smazáno");
    i18n.add_text(Locale::Cs, Key::SalesPersons, "Prodejci");
    i18n.add_text(Locale::Cs, Key::BasicInformation, "Základní informace");
    i18n.add_text(
        Locale::Cs,
        Key::LoadingBillingPeriods,
        "Načítám fakturační období...",
    );
    i18n.add_text(
        Locale::Cs,
        Key::LoadingBillingPeriodDetails,
        "Načítám detaily fakturačního období...",
    );
    i18n.add_text(
        Locale::Cs,
        Key::CreateBillingPeriod,
        "Vytvořit fakturační období",
    );
    i18n.add_text(Locale::Cs, Key::Period, "Období");
    i18n.add_text(
        Locale::Cs,
        Key::NoSalesPersonsInBillingPeriod,
        "V tomto fakturačním období nejsou žádní prodejci.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SalesPersonsIncluded,
        "{count} prodejců zahrnuto",
    );
    i18n.add_text(
        Locale::Cs,
        Key::FilterSalesPersonsByName,
        "Filtrovat prodejce podle jména...",
    );
    i18n.add_text(
        Locale::Cs,
        Key::NoSalesPersonsMatchFilter,
        "Žádní prodejci neodpovídají filtru '{filter}'.",
    );
    i18n.add_text(Locale::Cs, Key::ShowActive, "Aktivní");
    i18n.add_text(Locale::Cs, Key::ShowInactive, "Zobrazit neaktivní");
    i18n.add_text(Locale::Cs, Key::ShowPaid, "Placené");
    i18n.add_text(Locale::Cs, Key::ShowUnpaid, "Zobrazit neplacené");
    i18n.add_text(Locale::Cs, Key::CommittedVoluntaryLabel, "Dobrovolný závazek (h)");
    i18n.add_text(
        Locale::Cs,
        Key::CommittedVoluntaryHelp,
        "Přislíbené dobrovolné hodiny.",
    );
    i18n.add_text(Locale::Cs, Key::EmployeesShowAll, "vše");
    i18n.add_text(Locale::Cs, Key::Values, "Hodnoty");
    i18n.add_text(Locale::Cs, Key::Delta, "Delta");
    i18n.add_text(Locale::Cs, Key::YtdFrom, "YTD Od");
    i18n.add_text(Locale::Cs, Key::YtdTo, "YTD Do");
    i18n.add_text(Locale::Cs, Key::FullYear, "Celý rok");
    i18n.add_text(
        Locale::Cs,
        Key::InvalidBillingPeriodId,
        "Neplatné ID fakturačního období",
    );
    i18n.add_text(Locale::Cs, Key::SelectEndDateForNewBillingPeriod, "Vyberte datum ukončení pro nové fakturační období. Datum zahájení bude vypočítáno automaticky.");

    // User management
    i18n.add_text(Locale::Cs, Key::UserManagement, "Správa uživatelů");
    i18n.add_text(Locale::Cs, Key::UserDetails, "Detaily uživatele");
    i18n.add_text(Locale::Cs, Key::SalesPersonDetails, "Detaily prodejce");
    i18n.add_text(Locale::Cs, Key::Users, "Uživatelé");
    i18n.add_text(Locale::Cs, Key::UsersCount, "{count} uživatelů");
    i18n.add_text(Locale::Cs, Key::SalesPersonsCount, "{count} osob");
    i18n.add_text(
        Locale::Cs,
        Key::NoUsersFound,
        "Nebyli nalezeni žádní uživatelé",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AddFirstUserBelow,
        "Přidejte svého prvního uživatele níže",
    );
    i18n.add_text(
        Locale::Cs,
        Key::NoSalesPersonsFound,
        "Nebyli nalezeni žádní prodejci",
    );
    i18n.add_text(
        Locale::Cs,
        Key::CreateFirstSalesPersonBelow,
        "Vytvořte svého prvního prodejce níže",
    );
    i18n.add_text(Locale::Cs, Key::DeleteUser, "Smazat uživatele");
    i18n.add_text(Locale::Cs, Key::AddNewUser, "Přidat nového uživatele");
    i18n.add_text(Locale::Cs, Key::CreateUser, "Vytvořit uživatele");
    i18n.add_text(
        Locale::Cs,
        Key::CreateNewSalesPerson,
        "Vytvořit nového prodejce",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ManageRolesAndPermissions,
        "Spravovat role a oprávnění pro tohoto uživatele.",
    );
    i18n.add_text(Locale::Cs, Key::RoleAssignments, "Přiřazení rolí");
    i18n.add_text(Locale::Cs, Key::RolesCount, "{assigned} z {total} rolí");
    i18n.add_text(
        Locale::Cs,
        Key::NoRolesAvailable,
        "Nejsou k dispozici žádné role",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ContactAdministratorForRoles,
        "Kontaktujte svého správce pro nastavení rolí",
    );
    i18n.add_text(
        Locale::Cs,
        Key::BackToUserManagement,
        "Zpět na správu uživatelů",
    );
    i18n.add_text(Locale::Cs, Key::ShiftplanColor, "Barva plánu směn");
    i18n.add_text(Locale::Cs, Key::ColorPreview, "Náhled barvy");
    i18n.add_text(Locale::Cs, Key::Settings, "Nastavení");
    i18n.add_text(
        Locale::Cs,
        Key::ThisPersonReceivesPayment,
        "Tato osoba dostává mzdu",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ThisPersonIsInactive,
        "Tato osoba je neaktivní",
    );
    i18n.add_text(Locale::Cs, Key::UserAccount, "Uživatelský účet");
    i18n.add_text(
        Locale::Cs,
        Key::ConnectUserAccount,
        "Připojit uživatelský účet",
    );
    // User invitations
    i18n.add_text(Locale::Cs, Key::UserInvitations, "Uživatelské pozvánky");
    i18n.add_text(
        Locale::Cs,
        Key::UserInvitationsLoadError,
        "Nepodařilo se načíst pozvánky. Podrobnosti viz chybové okno.",
    );
    i18n.add_text(Locale::Cs, Key::GenerateInvitation, "Vytvořit pozvánku");
    i18n.add_text(Locale::Cs, Key::InvitationLink, "Odkaz na pozvánku");
    i18n.add_text(Locale::Cs, Key::RevokeInvitation, "Zrušit");
    i18n.add_text(Locale::Cs, Key::RevokeSession, "Zrušit relaci");
    i18n.add_text(Locale::Cs, Key::InvitationStatus, "Stav");
    i18n.add_text(Locale::Cs, Key::ExpirationHours, "Platnost (hodiny)");
    i18n.add_text(Locale::Cs, Key::InvitationCopied, "Zkopírováno!");
    i18n.add_text(Locale::Cs, Key::Valid, "Platná");
    i18n.add_text(Locale::Cs, Key::Expired, "Vypršela");
    i18n.add_text(Locale::Cs, Key::Redeemed, "Uplatněna");
    i18n.add_text(Locale::Cs, Key::SessionRevoked, "Relace zrušena");
    i18n.add_text(
        Locale::Cs,
        Key::NoInvitationsFound,
        "Žádné pozvánky nenalezeny",
    );
    i18n.add_text(
        Locale::Cs,
        Key::GenerateFirstInvitation,
        "Vytvořte první pozvánku níže",
    );
    i18n.add_text(Locale::Cs, Key::InvitationsCount, "{count} pozvánky");
    i18n.add_text(
        Locale::Cs,
        Key::GenerateNewInvitation,
        "Vytvořit novou pozvánku",
    );
    i18n.add_text(
        Locale::Cs,
        Key::OptionalExpirationHours,
        "Platnost (hodiny)",
    );
    i18n.add_text(Locale::Cs, Key::SaveChanges, "Uložit změny");
    i18n.add_text(
        Locale::Cs,
        Key::LoadingSalesPersonDetails,
        "Načítám detaily prodejce...",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SalesPersonSavedSuccessfully,
        "Prodejce byl úspěšně uložen!",
    );
    i18n.add_text(
        Locale::Cs,
        Key::EditSalesPersonInformation,
        "Upravit informace o prodejci",
    );
    i18n.add_text(
        Locale::Cs,
        Key::CreateNewSalesPersonTitle,
        "Vytvořit nového prodejce",
    );
    i18n.add_text(Locale::Cs, Key::Paid, "Placený");
    i18n.add_text(Locale::Cs, Key::Volunteer, "Dobrovolné");
    i18n.add_text(Locale::Cs, Key::Inactive, "Neaktivní");
    i18n.add_text(Locale::Cs, Key::Login, "Přihlásit se");
    i18n.add_text(Locale::Cs, Key::LogoutUser, "Odhlásit {user}");
    i18n.add_text(Locale::Cs, Key::ShiftplanReport, "Zpráva plánu směn");
    i18n.add_text(
        Locale::Cs,
        Key::GenerateShiftplanReport,
        "Generovat zprávu plánu směn",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanReportGenerated,
        "Zpráva plánu směn vygenerována",
    );
    i18n.add_text(Locale::Cs, Key::CopyToClipboard, "Kopírovat do schránky");
    i18n.add_text(
        Locale::Cs,
        Key::CopiedToClipboard,
        "Zkopírováno do schránky!",
    );
    i18n.add_text(
        Locale::Cs,
        Key::CopyFailed,
        "Chyba při kopírování do schránky",
    );

    // Delete billing period
    i18n.add_text(Locale::Cs, Key::DeleteBillingPeriod, "Smazat");
    i18n.add_text(
        Locale::Cs,
        Key::ConfirmDeleteBillingPeriod,
        "Opravdu chcete smazat fakturační období {period}? Tuto akci nelze vrátit zpět.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::DeleteBillingPeriodError,
        "Nepodařilo se smazat fakturační období: {error}",
    );

    // My Shifts page
    i18n.add_text(Locale::Cs, Key::MyShifts, "Moje směny");
    i18n.add_text(
        Locale::Cs,
        Key::NoShiftsFound,
        "Žádné směny pro toto období nenalezeny.",
    );

    // Text templates
    i18n.add_text(Locale::Cs, Key::TemplateEngine, "Šablonovací engine");
    i18n.add_text(Locale::Cs, Key::TemplateEngineTera, "Tera");
    i18n.add_text(Locale::Cs, Key::TemplateEngineMiniJinja, "MiniJinja");

    // Day view
    i18n.add_text(Locale::Cs, Key::ViewModeWeek, "Týden");
    i18n.add_text(Locale::Cs, Key::ViewModeDay, "Den");

    // Weekly overview chart
    i18n.add_text(Locale::Cs, Key::ChartRequiredHours, "Požadované hodiny");
    i18n.add_text(Locale::Cs, Key::PreviousYear, "Předchozí rok");
    i18n.add_text(Locale::Cs, Key::NextYear, "Další rok");
    i18n.add_text(Locale::Cs, Key::WeekShort, "T");

    // Shiftplan assignments
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanAssignments,
        "Přiřazení plánů směn",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanAssignmentsInfo,
        "Žádný výběr znamená, že tato osoba může být zařazena do všech plánů směn.",
    );
    i18n.add_text(Locale::Cs, Key::PermissionLevelAvailable, "Dostupný");
    i18n.add_text(
        Locale::Cs,
        Key::PermissionLevelPlannerOnly,
        "Pouze plánovač",
    );
    i18n.add_text(
        Locale::Cs,
        Key::BookingForbidden,
        "Tato osoba není oprávněna pro tento plán směn.",
    );

    // Employees page
    i18n.add_text(Locale::Cs, Key::SearchPlaceholder, "Hledat…");
    i18n.add_text(Locale::Cs, Key::OtherHours, "Ostatní hodiny");
    i18n.add_text(Locale::Cs, Key::More, "Více");
    i18n.add_text(Locale::Cs, Key::BackToList, "Zpět");
    i18n.add_text(Locale::Cs, Key::HoursUnderTarget, "pod cílem");
    i18n.add_text(Locale::Cs, Key::HoursOverTarget, "nad cíl");
    i18n.add_text(Locale::Cs, Key::TargetReached, "Cíl splněn");

    // User management page
    i18n.add_text(Locale::Cs, Key::ColumnLinkedUser, "Propojený uživatel");
    i18n.add_text(
        Locale::Cs,
        Key::ColumnLinkedSalesPerson,
        "Propojený prodejce",
    );
    i18n.add_text(Locale::Cs, Key::ColumnRoles, "Role");
    i18n.add_text(Locale::Cs, Key::ColumnType, "Typ");
    i18n.add_text(Locale::Cs, Key::Unlinked, "—");
    i18n.add_text(Locale::Cs, Key::DeleteUserConfirmTitle, "Smazat uživatele");
    i18n.add_text(
        Locale::Cs,
        Key::DeleteUserConfirmBody,
        "Opravdu chcete smazat uživatele {username}? Tuto akci nelze vrátit zpět.",
    );

    // Personen-Verzeichnis (Phase 62)
    i18n.add_text(Locale::Cs, Key::ColumnUsername, "Uživatelské jméno");
    i18n.add_text(Locale::Cs, Key::PersonKindLinked, "Propojeno");
    i18n.add_text(Locale::Cs, Key::PersonKindSalesPersonOnly, "Pouze prodejce");
    i18n.add_text(Locale::Cs, Key::PersonKindUserOnly, "Pouze uživatel");
    i18n.add_text(Locale::Cs, Key::PersonDirectorySearchEmptyHeading, "Žádné shody");
    i18n.add_text(
        Locale::Cs,
        Key::PersonDirectorySearchEmptyBody,
        "Zkuste jiné jméno nebo uživatelské jméno.",
    );

    // Personen-Detailansicht (Phase 63)
    // Seitenrahmen
    i18n.add_text(
        Locale::Cs,
        Key::PersonDetailLinkedNote,
        "Propojeno — záznam prodejce a uživatele sdílí tuto identitu.",
    );
    i18n.add_text(Locale::Cs, Key::PersonDetailNotFound, "Tento záznam již neexistuje.");

    // Anlege-Dialog (D-63-03: der eine Anlege-Einstieg, zugleich Dialogtitel)
    i18n.add_text(Locale::Cs, Key::CreatePersonEntry, "Přidat záznam");
    i18n.add_text(Locale::Cs, Key::CreatePersonEntryDisplayName, "Zobrazované jméno");
    i18n.add_text(Locale::Cs, Key::CreatePersonEntryWantsLogin, "Dostane přihlášení");
    i18n.add_text(Locale::Cs, Key::CreatePersonEntryWantsSalesPerson, "Dostane záznam prodejce");
    i18n.add_text(
        Locale::Cs,
        Key::CreatePersonEntryValidationHint,
        "Je potřeba alespoň přihlášení nebo záznam prodejce.",
    );
    i18n.add_text(Locale::Cs, Key::CreatePersonEntrySubmit, "Vytvořit");

    // Facet-Add (PADM-03, D-63-02: woertliche Seed-Benennung)
    i18n.add_text(Locale::Cs, Key::AddLoginToEntry, "Přidat přihlášení");
    i18n.add_text(Locale::Cs, Key::AddSalesPersonToEntry, "Přidat prodejce");

    // Missing-Facet-Karte
    i18n.add_text(Locale::Cs, Key::MissingLoginHeading, "Zatím žádné přihlášení");
    i18n.add_text(Locale::Cs, Key::MissingLoginBody, "Tento záznam ještě nemá uživatelský účet.");
    i18n.add_text(Locale::Cs, Key::MissingSalesPersonHeading, "Zatím žádný záznam prodejce");
    i18n.add_text(
        Locale::Cs,
        Key::MissingSalesPersonBody,
        "Tento záznam ještě nemá záznam prodejce.",
    );

    // Kandidaten-Picker (PADM-04, D-63-02)
    i18n.add_text(Locale::Cs, Key::LinkExistingUser, "Propojit stávajícího uživatele");
    i18n.add_text(Locale::Cs, Key::LinkExistingSalesPerson, "Propojit stávajícího prodejce");
    i18n.add_text(
        Locale::Cs,
        Key::CandidatePickerEmptyUser,
        "Nejsou k dispozici žádné nepropojené uživatelské účty.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::CandidatePickerEmptySalesPerson,
        "Nejsou k dispozici žádní nepropojení prodejci.",
    );
    i18n.add_text(Locale::Cs, Key::LinkCandidateConfirm, "Propojit");
    i18n.add_text(
        Locale::Cs,
        Key::PersonLinkConflict,
        "Tento cíl byl mezitím již propojen. Seznam se aktualizuje.",
    );

    // Verknuepfung loesen (D-63-05: harmlos und umkehrbar)
    i18n.add_text(Locale::Cs, Key::UnlinkAction, "Zrušit propojení");
    i18n.add_text(Locale::Cs, Key::UnlinkConfirmTitle, "Zrušit propojení?");
    i18n.add_text(
        Locale::Cs,
        Key::UnlinkConfirmBody,
        "{name} bude rozdělen na dva samostatné záznamy: jeden pro prodejce, jeden pro uživatele. Oba zůstanou zcela zachovány.",
    );

    // Login loeschen (Hard Delete)
    i18n.add_text(Locale::Cs, Key::DeleteLoginAction, "Smazat přihlášení");
    i18n.add_text(Locale::Cs, Key::DeleteLoginConfirmTitle, "Smazat přihlášení?");
    i18n.add_text(
        Locale::Cs,
        Key::DeleteLoginConfirmBody,
        "Přihlášení, role a otevřené pozvánky budou trvale smazány.",
    );

    // Verkaeufer loeschen (Soft Delete, D-63-06)
    i18n.add_text(Locale::Cs, Key::DeleteSalesPersonAction, "Smazat prodejce");
    i18n.add_text(Locale::Cs, Key::DeleteSalesPersonConfirmTitle, "Smazat prodejce?");
    i18n.add_text(
        Locale::Cs,
        Key::DeleteSalesPersonConfirmBody,
        "Směny, evidence hodin a historie vyúčtování zůstanou v databázi zachovány, ale zmizí ze všech pohledů.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::DeleteSalesPersonConfirmHint,
        "Alternativa: nastavte {name} jako neaktivní a vyřaďte je z plánování, aniž byste odstranili historii.",
    );

    // Gemeinsame Zusaetze beider Loesch-Bestaetigungen
    i18n.add_text(Locale::Cs, Key::DeleteConfirmIrreversible, "Tuto akci nelze vrátit zpět.");
    i18n.add_text(
        Locale::Cs,
        Key::DeleteConfirmLastFacet,
        "Toto je jediná zbývající podoba tohoto záznamu — po smazání záznam zcela zmizí ze seznamu.",
    );

    // Working-hours mini overview (cards / table layout toggle)
    i18n.add_text(Locale::Cs, Key::WorkingHoursLayoutCards, "Karty");
    i18n.add_text(Locale::Cs, Key::WorkingHoursLayoutTable, "Tabulka");
    i18n.add_text(Locale::Cs, Key::WorkingHoursTableEmployee, "Zaměstnanec");
    i18n.add_text(Locale::Cs, Key::WorkingHoursTableActual, "Skutečnost");
    i18n.add_text(Locale::Cs, Key::WorkingHoursTableTarget, "Cíl");
    i18n.add_text(Locale::Cs, Key::WorkingHoursTableUtilization, "Vytížení");
    i18n.add_text(Locale::Cs, Key::WorkingHoursTableTotal, "Celkem");

    // Absence management (Phase 8)
    i18n.add_text(Locale::Cs, Key::AbsencePageTitle, "Nepřítomnosti");
    i18n.add_text(
        Locale::Cs,
        Key::AbsencePageSubtitle,
        "Dovolená, nemoc a neplacené volno jako období. Hodiny za den vycházejí z platné pracovní smlouvy.",
    );
    i18n.add_text(Locale::Cs, Key::AbsenceMenuLabel, "Nepřítomnosti");
    i18n.add_text(Locale::Cs, Key::AbsenceNewBtn, "Nová nepřítomnost");
    i18n.add_text(Locale::Cs, Key::AbsenceModalCreateBtn, "Vytvořit");
    i18n.add_text(Locale::Cs, Key::AbsenceModalSaveBtn, "Uložit");
    i18n.add_text(Locale::Cs, Key::AbsenceModalCancelBtn, "Zrušit");
    i18n.add_text(Locale::Cs, Key::AbsenceModalDeleteBtn, "Smazat");
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceEmptyFilterHeading,
        "Žádné výsledky",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceEmptyFilterBody,
        "Žádné nepřítomnosti neodpovídají filtru. Resetuj filtr nebo vytvoř novou nepřítomnost.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceEmptySelfHeading,
        "Zatím žádné nepřítomnosti",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceEmptySelfBody,
        "Vytvoř svou první nepřítomnost (dovolenou, nemoc nebo neplacené volno).",
    );
    i18n.add_text(Locale::Cs, Key::AbsenceFieldEmployee, "Zaměstnanec");
    i18n.add_text(Locale::Cs, Key::AbsenceFieldCategory, "Kategorie");
    i18n.add_text(Locale::Cs, Key::AbsenceFieldFrom, "Od");
    i18n.add_text(Locale::Cs, Key::AbsenceFieldTo, "Do (včetně)");
    i18n.add_text(Locale::Cs, Key::AbsenceFieldDescription, "Popis");
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceFieldDescriptionHint,
        "Volitelné — např. místo cesty nebo poznámka.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceModalCreateSubtitle,
        "Celodenní období. Hodiny vycházejí ze smlouvy.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceModalEditSubtitle,
        "Změny se ukládají s optimistickým zamykáním.",
    );
    i18n.add_text(Locale::Cs, Key::AbsencePreviewHeader, "Náhled");
    i18n.add_text(
        Locale::Cs,
        Key::AbsencePreviewFooter,
        "Svátky v období se počítají jako 0 h. Hodiny za den vycházejí ze smlouvy platné v daný den.",
    );
    i18n.add_text(Locale::Cs, Key::AbsenceCategoryVacation, "Dovolená");
    i18n.add_text(Locale::Cs, Key::AbsenceCategorySickLeave, "Nemoc");
    i18n.add_text(Locale::Cs, Key::AbsenceCategoryUnpaidLeave, "Neplacené");
    i18n.add_text(Locale::Cs, Key::AbsenceFilterCategoryLabel, "Kategorie");
    i18n.add_text(Locale::Cs, Key::AbsenceFilterCategoryAll, "Všechny");
    i18n.add_text(Locale::Cs, Key::AbsenceFilterPersonLabel, "Osoba");
    i18n.add_text(Locale::Cs, Key::AbsenceFilterPersonAll, "Všichni lidé");
    i18n.add_text(Locale::Cs, Key::AbsenceGroupEmployees, "Zaměstnanci");
    i18n.add_text(Locale::Cs, Key::AbsenceGroupVolunteers, "Dobrovolníci");
    i18n.add_text(Locale::Cs, Key::AbsenceFilterStatusLabel, "Stav");
    i18n.add_text(Locale::Cs, Key::AbsenceFilterStatusAll, "Všechny");
    i18n.add_text(Locale::Cs, Key::AbsenceStatusActive, "Aktivní");
    i18n.add_text(Locale::Cs, Key::AbsenceStatusPlanned, "Plánováno");
    i18n.add_text(Locale::Cs, Key::AbsenceStatusFinished, "Ukončeno");
    i18n.add_text(Locale::Cs, Key::AbsenceColEmployee, "Zaměstnanec");
    i18n.add_text(Locale::Cs, Key::AbsenceColRange, "Období");
    i18n.add_text(Locale::Cs, Key::AbsenceColCategory, "Kategorie");
    i18n.add_text(Locale::Cs, Key::AbsenceColStatus, "Stav");
    i18n.add_text(Locale::Cs, Key::AbsenceColWarnings, "Upozornění");
    i18n.add_text(Locale::Cs, Key::AbsenceDayUnit, "den");
    i18n.add_text(Locale::Cs, Key::AbsenceDaysUnit, "dny");
    i18n.add_text(Locale::Cs, Key::AbsenceOneWeek, "1 týden");
    i18n.add_text(
        Locale::Cs,
        Key::VacationEntitlementHero,
        "Nárok na dovolenou {year}",
    );
    i18n.add_text(Locale::Cs, Key::VacationDaysRemaining, "dnů zbývá");
    i18n.add_text(
        Locale::Cs,
        Key::VacationCardSelfTitle,
        "Tvé saldo dovolené",
    );
    i18n.add_text(
        Locale::Cs,
        Key::VacationCardSelfSubtitle,
        "Nárok ze smlouvy + převod z předchozího roku.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::VacationCardTeamTitle,
        "Nárok na dovolenou tým · {count} osob",
    );
    i18n.add_text(
        Locale::Cs,
        Key::VacationCardTeamSubtitle,
        "Součet za všechny placené zaměstnance.",
    );
    i18n.add_text(Locale::Cs, Key::VacationStatContract, "Smlouva");
    i18n.add_text(
        Locale::Cs,
        Key::VacationStatCarryover,
        "Převod '{year-1}'",
    );
    i18n.add_text(Locale::Cs, Key::VacationStatUsed, "Vyčerpáno");
    i18n.add_text(Locale::Cs, Key::VacationStatPending, "Čeká");
    i18n.add_text(Locale::Cs, Key::VacationStatRemaining, "Zbývá");
    i18n.add_text(Locale::Cs, Key::VacationOffsetComputedLabel, "vypočteno");
    i18n.add_text(Locale::Cs, Key::VacationOffsetLabel, "Offset");
    i18n.add_text(
        Locale::Cs,
        Key::VacationPerPersonHeader,
        "Podle osoby · seřazeno podle zbývajících dnů",
    );
    i18n.add_text(
        Locale::Cs,
        Key::VacationPerPersonShowAll,
        "Všechny ({count})",
    );
    i18n.add_text(Locale::Cs, Key::VacationPerPersonShowLess, "Méně");
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceStatSickLeaveDays,
        "Dny nemoci {year}",
    );
    i18n.add_text(Locale::Cs, Key::AbsenceStatUnpaidDays, "Neplacené {year}");
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceStatActive,
        "Aktivní nepřítomnosti",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceErrorRangeInverted,
        "Konec je před začátkem",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceErrorSelfOverlapHeader,
        "Vlastní překryv",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceErrorSelfOverlapBody,
        "Položka {category} od {from} do {to} se překrývá. Uprav období nebo kategorii.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceErrorVersionConflictHeader,
        "Položka byla změněna jinde",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceErrorVersionConflictBody,
        "Načti znovu a ulož. Tvé zadání zůstane zachováno.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceErrorVersionConflictReload,
        "Znovu načíst",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceErrorNetwork,
        "Chyba sítě. Zkus to znovu.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceWarningHeaderSingular,
        "Upozornění · 1 konflikt (neblokující)",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceWarningHeaderPlural,
        "Upozornění · {count} konfliktů (neblokující)",
    );
    i18n.add_text(Locale::Cs, Key::AbsenceWarningAcknowledgeBtn, "Rozumím");
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceWarningOverlapsBooking,
        "Existující rezervace dne {date} se s touto nepřítomností překrývá.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceWarningOverlapsManual,
        "Den ručně označený jako nedostupný se překrývá. Po cutoveru je záznam nadbytečný.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceDeleteConfirmTitle,
        "Smazat nepřítomnost?",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceDeleteConfirmBody,
        "Měkké smazání — položka zůstane v auditních záznamech, ale nebude se počítat v reportech ani zobrazovat v plánu směn.",
    );
    i18n.add_text(Locale::Cs, Key::AbsenceDeleteConfirmBtn, "Smazat");
    i18n.add_text(Locale::Cs, Key::AbsenceDeleteCancelBtn, "Zrušit");
    i18n.add_text(Locale::Cs, Key::EmployeeWorkDetailsDeleteBtn, "Smazat smlouvu");
    i18n.add_text(Locale::Cs, Key::EmployeeWorkDetailsDeleteConfirmTitle, "Smazat smlouvu?");
    i18n.add_text(Locale::Cs, Key::EmployeeWorkDetailsDeleteConfirmBody, "Opravdu smazat tuto smlouvu? Položka zůstane v auditních záznamech, ale nebude se počítat v reportech.");
    i18n.add_text(Locale::Cs, Key::EmployeeWorkDetailsDeleteConfirmBtn, "Smazat");
    i18n.add_text(Locale::Cs, Key::AbsenceFilterShowPast, "Zobrazit minulé");
    i18n.add_text(Locale::Cs, Key::AbsenceFilterCounter, "{n} z {m}");

    // AbsenceConvertModal (Phase 8.6: přejmenováno z CutoverManualConvert*/CutoverEdit*).
    i18n.add_text(Locale::Cs, Key::AbsenceConvertModalTitle, "Ručně nastavit dovolenou");
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceConvertModalHelp,
        "Rozsah dat zadáváš přímo, místo aby ho hádala heuristika.",
    );
    i18n.add_text(Locale::Cs, Key::AbsenceConvertAmountLabel, "Hodnota (h)");
    i18n.add_text(Locale::Cs, Key::AbsenceConvertStartLabel, "Od");
    i18n.add_text(Locale::Cs, Key::AbsenceConvertEndLabel, "Do");
    i18n.add_text(Locale::Cs, Key::AbsenceConvertBtnSubmit, "Vytvořit");
    i18n.add_text(Locale::Cs, Key::AbsenceConvertBtnCancel, "Zahodit změny");
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceConvertErrStartAfterEnd,
        "Datum začátku musí být před koncem nebo stejné.",
    );

    // Phase 8.3 — Halbtag-Support (Absence).
    i18n.add_text(Locale::Cs, Key::AbsenceFieldDayFraction, "Část dne");
    i18n.add_text(Locale::Cs, Key::AbsenceDayFractionFull, "Celý den");
    i18n.add_text(Locale::Cs, Key::AbsenceDayFractionHalf, "Půl dne");
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceFieldDayFractionFullHint,
        "Spotřebovává plnou smluvní sazbu za každý den.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceFieldDayFractionHalfHint,
        "Spotřebovává 0,5 dne dovolené za každý den v období.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::AbsencePreviewFooterHalfDay,
        "Půldenní: zobrazené hodiny jsou již vydělené dvěma.",
    );

    // Phase 8.5 Plan 06 — Stundenbasierte Marker inline in Absence-Liste.
    i18n.add_text(Locale::Cs, Key::AbsenceHourlyBadge, "hodinové záznamy");
    i18n.add_text(Locale::Cs, Key::AbsenceEditHoursAction, "Upravit hodiny");
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceConvertToRangeAction,
        "Převést na rozsah",
    );
    i18n.add_text(Locale::Cs, Key::AbsenceHourlyAmountLabel, "hod.");
    // Phase 20 Plan 01 — UV-03: ⚠️ indikátor tooltip.
    i18n.add_text(
        Locale::Cs,
        Key::AbsenceHourlyWarnIndicator,
        "Dosud nepřevedeno na období — převeďte prosím",
    );

    // Phase 8.5 Plan 07 — Jemný migrační hint v dialogu Pracovní hodiny (D-10/D-11).
    i18n.add_text(
        Locale::Cs,
        Key::ExtraHoursAbsenceHint,
        "Pro celé dovolené nebo nepřítomnosti prosím použij masku nepřítomností.",
    );
    i18n.add_text(Locale::Cs, Key::ExtraHoursAbsenceHintLink, "Na nepřítomnosti");

    // Phase 9 — Booking-Flow Reverse-Warnings (FUI-A-05).
    i18n.add_text(
        Locale::Cs,
        Key::BookingWarningDialogHeaderSingular,
        "Upozornění · 1 konflikt",
    );
    i18n.add_text(
        Locale::Cs,
        Key::BookingWarningDialogHeaderPlural,
        "Upozornění · {count} konflikty",
    );
    i18n.add_text(Locale::Cs, Key::BookingWarningDismiss, "Zavřít upozornění");
    i18n.add_text(
        Locale::Cs,
        Key::BookingWarningOnAbsenceDay,
        "{person} je dne {date} nepřítomen jako {category}.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::BookingWarningOnUnavailableDay,
        "{person} je v týdnu {week}/{year} ({day}) označen jako nedostupný.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::BookingWarningPaidLimitExceeded,
        "Překročen limit placených zaměstnanců ({current}/{max}).",
    );

    // Phase 23 — Editor kapacity slotu (FUI-02).
    i18n.add_text(
        Locale::Cs,
        Key::MaxPaidEmployeesLabel,
        "Max. placených zaměstnanců",
    );
    i18n.add_text(Locale::Cs, Key::MaxPaidEmployeesHint, "Prázdné = bez limitu");
    i18n.add_text(
        Locale::Cs,
        Key::MaxPaidEmployeesOverageHint,
        "Aktuálně {current} placených (limit: {limit})",
    );

    // Quick-260613-jxe — Navigace rokem na stránce nepřítomností.
    i18n.add_text(Locale::Cs, Key::AbsenceYearNavPrev, "Předchozí rok");
    i18n.add_text(Locale::Cs, Key::AbsenceYearNavNext, "Další rok");

    // Phase 22 — HR-only blok statistik zaměstnance (STAT-01/STAT-02).
    i18n.add_text(Locale::Cs, Key::StatisticsHeading, "Statistika");
    i18n.add_text(
        Locale::Cs,
        Key::AverageWorkedHoursPerWeek,
        "Průměrně odpracované hodiny za týden",
    );
    i18n.add_text(Locale::Cs, Key::StatisticsIncludedWeeks, "Započítané týdny");
    // Phase 47 — Wochentag-Anwesenheits-Muster (RPT-02/RPT-03).
    i18n.add_text(Locale::Cs, Key::WeekdayShortMon, "Po");
    i18n.add_text(Locale::Cs, Key::WeekdayShortTue, "Út");
    i18n.add_text(Locale::Cs, Key::WeekdayShortWed, "St");
    i18n.add_text(Locale::Cs, Key::WeekdayShortThu, "Čt");
    i18n.add_text(Locale::Cs, Key::WeekdayShortFri, "Pá");
    i18n.add_text(Locale::Cs, Key::WeekdayShortSat, "So");
    i18n.add_text(Locale::Cs, Key::WeekdayShortSun, "Ne");
    i18n.add_text(
        Locale::Cs,
        Key::WeekdayAttendanceTooltip,
        "Počet pracovních dní podle dne v týdnu a podíl vůči započítaným kalendářním týdnům v období",
    );
    i18n.add_text(
        Locale::Cs,
        Key::WeekdayAttendanceEmpty,
        "Žádné započítané kalendářní týdny v období",
    );
    i18n.add_text(Locale::Cs, Key::WeekdayAttendanceLabel, "Docházka / den");
    i18n.add_text(Locale::Cs, Key::WeekdayAttendanceColDay, "Den");
    i18n.add_text(Locale::Cs, Key::WeekdayAttendanceColCount, "Docházka");
    i18n.add_text(Locale::Cs, Key::WeekdayAttendanceColHours, "Hodiny");
    i18n.add_text(Locale::Cs, Key::WeekdayAttendanceColShare, "% hodin");
    i18n.add_text(Locale::Cs, Key::WeekdayAttendanceRowTotal, "Σ");

    // Phase 24 — Konfigurace vynucení limitu placených (D-24-06, D-24-03, D-24-05).
    i18n.add_text(
        Locale::Cs,
        Key::SettingsPaidLimitToggleLabel,
        "Vynucení limitu placených zaměstnanců",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsPaidLimitToggleDescription,
        "Pokud je aktivováno, překročení limitu placených zaměstnanců je blokováno pro uživatele bez oprávnění schichtplannera.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsPaidLimitToggleOn,
        "Tvrdé (blokující)",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsPaidLimitToggleOff,
        "Měkké (pouze upozornění)",
    );
    i18n.add_text(Locale::Cs, Key::SettingsSaved, "Uloženo.");
    i18n.add_text(
        Locale::Cs,
        Key::SettingsSaveError,
        "Nastavení se nepodařilo uložit.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanPaidOverageSectionHeader,
        "Limit placených zaměstnanců tento týden překročen",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanPaidOverageRow,
        "{slot}: {current}/{max} placených",
    );
    i18n.add_text(
        Locale::Cs,
        Key::BookingBlockedPaidLimit,
        "Limit placených zaměstnanců dosažen — překročit ho mohou pouze schichtplanneři.",
    );

    // Phase 25 — Automatické připisování svátků od (D-25-06, HCFG-02).
    i18n.add_text(
        Locale::Cs,
        Key::SettingsHolidayAutoCreditLabel,
        "Automatické připisování svátků od",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsHolidayAutoCreditDescription,
        "Svátky od tohoto data jsou automaticky připisovány. Prázdné = automatika vypnuta.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsHolidayAutoCreditSave,
        "Uložit datum",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsHolidayAutoCreditClear,
        "Smazat (deaktivovat)",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsHolidayAutoCreditUnsetHint,
        "Nenastaveno — automatika je vypnuta.",
    );

    // Phase 51 — Zkracování slotů v krátkých dnech aktivní od (D-51-07, SHC-06).
    i18n.add_text(
        Locale::Cs,
        Key::SettingsShortdayClippingLabel,
        "Zkracování slotů v krátkých dnech aktivní od",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsShortdayClippingDescription,
        "Od tohoto data se sloty v krátkých dnech zkracují na čas cutoff (zobrazení i hodiny). Prázdné = zkracování vypnuto.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsShortdayClippingUnsetHint,
        "Nenastaveno — zkracování vypnuto.",
    );

    // Phase 26 — NAV-01 obousměrné navigační odkazy (D-26-06).
    i18n.add_text(Locale::Cs, Key::NavToMyAbsences, "Moje absence");
    i18n.add_text(Locale::Cs, Key::NavToEmployeeAbsences, "Absence – {name}");
    i18n.add_text(Locale::Cs, Key::NavToMyTimeAccount, "Moje časové konto");
    i18n.add_text(Locale::Cs, Key::NavToEmployeeReport, "Časové konto – {name}");

    // Phase 32 — Personifikace UI (D-32-08).
    i18n.add_text(Locale::Cs, Key::ImpersonateActAs, "🥸 Jednat");
    i18n.add_text(Locale::Cs, Key::ImpersonateBanner, "Jednáš jako {user}.");
    i18n.add_text(Locale::Cs, Key::ImpersonateStop, "Ukončit personifikaci");
    i18n.add_text(
        Locale::Cs,
        Key::ImpersonateP10Hint,
        "Funkce pouze pro administrátory jsou deaktivovány při jednání jako ne-admin; ukončení je kdykoli dostupné.",
    );

    // Phase 33 — Zvláštní dny Nastavení Card-3 + rozbalovací nabídka v plánu směn (SPD-04).
    i18n.add_text(
        Locale::Cs,
        Key::SettingsSpecialDaysSectionLabel,
        "Zvláštní dny",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsSpecialDaysSectionDescription,
        "Správa svátků a zkrácených dnů pro plán směn.",
    );
    i18n.add_text(Locale::Cs, Key::SettingsSpecialDaysYearLabel, "Rok");
    i18n.add_text(Locale::Cs, Key::SettingsSpecialDaysDateLabel, "Datum");
    i18n.add_text(Locale::Cs, Key::SettingsSpecialDaysTypeLabel, "Typ");
    i18n.add_text(Locale::Cs, Key::SettingsSpecialDaysTypeHoliday, "Svátek");
    i18n.add_text(
        Locale::Cs,
        Key::SettingsSpecialDaysTypeShortDay,
        "Zkrácený den",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsSpecialDaysTimeLabel,
        "Konec zkráceného dne (čas)",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsSpecialDaysAddBtn,
        "Přidat zvláštní den",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsSpecialDaysEmptyBody,
        "Žádné zvláštní dny v roce {year}. Vyberte výše datum pro přidání prvního.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsSpecialDaysDuplicateHint,
        "Pro toto datum již existuje zvláštní den — vytvořením bude nahrazen.",
    );
    i18n.add_text(Locale::Cs, Key::SettingsSpecialDaysDeleteBtn, "Smazat");
    i18n.add_text(
        Locale::Cs,
        Key::SettingsSpecialDaysDeleteError,
        "Smazání se nezdařilo.",
    );
    i18n.add_text(Locale::Cs, Key::SettingsSpecialDaysCalendarWeekAbbr, "KT");
    i18n.add_text(Locale::Cs, Key::ShiftplanDayTypeHoliday, "Svátek");
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanDayTypeShortDay,
        "Zkrácený den",
    );
    i18n.add_text(Locale::Cs, Key::ShiftplanDayTypeNone, "Nic");
    i18n.add_text(Locale::Cs, Key::ShiftplanDayShortDayConfirm, "Uložit čas");

    // Week status (KW-Status) — D-39-09
    i18n.add_text(Locale::Cs, Key::WeekStatusUnset, "Žádný");
    i18n.add_text(Locale::Cs, Key::WeekStatusInPlanning, "V plánování");
    i18n.add_text(Locale::Cs, Key::WeekStatusPlanned, "Naplánováno");
    i18n.add_text(Locale::Cs, Key::WeekStatusLocked, "Uzamčeno");
    i18n.add_text(
        Locale::Cs,
        Key::WeekStatusSetError,
        "Nepodařilo se uložit stav týdne.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::WeekStatusChangeAriaLabel,
        "Změnit stav týdne",
    );

    // Phase 46 (HYG-04): Rozevírací nabídka struktury směn — popisky.
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanEditStructure,
        "Upravit strukturu",
    );
    i18n.add_text(
        Locale::Cs,
        Key::ShiftplanNormalMode,
        "Normální zobrazení",
    );
    i18n.add_text(Locale::Cs, Key::ShiftplanNewSlot, "Nový slot");

    // Phase 48 (EXP-02 / EXP-03) — Karta PDF-exportu do Nextcloudu.
    i18n.add_text(
        Locale::Cs,
        Key::SettingsPdfExportTitle,
        "PDF export do Nextcloudu",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsPdfExportHelp,
        "Backendová úloha renderuje týdenní směnové plány jako PDF a pravidelně je nahrává do Nextcloudu.",
    );
    i18n.add_text(Locale::Cs, Key::SettingsPdfExportEnabled, "Export povolen");
    i18n.add_text(Locale::Cs, Key::SettingsPdfExportUrl, "URL Nextcloudu");
    i18n.add_text(Locale::Cs, Key::SettingsPdfExportUser, "Uživatel WebDAV");
    i18n.add_text(Locale::Cs, Key::SettingsPdfExportToken, "Aplikační token");
    i18n.add_text(
        Locale::Cs,
        Key::SettingsPdfExportTokenPlaceholder,
        "(beze změny, sem zadejte nový token)",
    );
    i18n.add_text(Locale::Cs, Key::SettingsPdfExportTargetFolder, "Cílová složka");
    i18n.add_text(Locale::Cs, Key::SettingsPdfExportWeeksHorizon, "Horizont týdnů");
    i18n.add_text(Locale::Cs, Key::SettingsPdfExportCronSchedule, "Cron plán");
    i18n.add_text(Locale::Cs, Key::SettingsPdfExportSave, "Uložit");
    i18n.add_text(
        Locale::Cs,
        Key::SettingsPdfExportSaveSuccess,
        "Konfigurace uložena",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsPdfExportSaveError,
        "Uložení selhalo",
    );
    i18n.add_text(Locale::Cs, Key::SettingsPdfExportTriggerNow, "Exportovat nyní");
    i18n.add_text(
        Locale::Cs,
        Key::SettingsPdfExportTriggerNowSuccess,
        "Export spuštěn (běží na pozadí)",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsPdfExportTriggerNowError,
        "Export se nepodařilo spustit",
    );
    i18n.add_text(Locale::Cs, Key::SettingsPdfExportLastSuccess, "Poslední úspěch:");
    i18n.add_text(Locale::Cs, Key::SettingsPdfExportLastError, "Poslední chyba:");
    i18n.add_text(
        Locale::Cs,
        Key::SettingsPdfExportStatusEmpty,
        "Zatím žádné spuštění",
    );

    // Phase 56-05 (REB-AUTO-02/04) — F4 automatické dobrovolné přeúčtování.
    // [ASSUMED] cs-Übersetzung analog EN/DE-Konvention — native-check als Manual-Verify.
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingTitle,
        "Automatické dobrovolné přeúčtování",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingHelp,
        "Automaticky přeúčtuje přebytečné dobrovolné hodiny limitovaných zaměstnanců každý týden. Datum aktivace určuje, od kterého týdne automatika běží.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingActiveFromLabel,
        "Datum aktivace (aktivní od)",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingActiveFromUnsetHint,
        "Datum aktivace není nastaveno — automatika je vypnutá.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingBackfillTitle,
        "Jednorázový backfill (historické zavedení)",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingFromWeekLabel,
        "Od týdne",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingFromWeekPlaceholder,
        "2026-W20",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingDryRun,
        "Náhled (dry run)",
    );
    i18n.add_text(Locale::Cs, Key::SettingsVoluntaryRebookingApply, "Použít");
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingColPerson,
        "Osoba",
    );
    i18n.add_text(Locale::Cs, Key::SettingsVoluntaryRebookingColWeek, "Týden");
    i18n.add_text(Locale::Cs, Key::SettingsVoluntaryRebookingColIst, "Skutečnost");
    i18n.add_text(Locale::Cs, Key::SettingsVoluntaryRebookingColSoll, "Plán");
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingColCommitted,
        "Přislíbeno",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingColExcess,
        "Přebytek",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingColWouldBook,
        "Účtuje",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingColSkipped,
        "Přeskočeno",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingPreviewSummary,
        "Celkem kandidátů / již zpracováno:",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingPreviewEmpty,
        "V tomto rozsahu nejsou žádní kandidáti.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingRunning,
        "Backfill probíhá …",
    );
    i18n.add_text(
        Locale::Cs,
        Key::SettingsVoluntaryRebookingError,
        "Backfill selhal",
    );

    // Phase 54: HR-only Dobrovolne-hodiny-konto (VOL-STAT-01/02).
    // [ASSUMED] cs-Uebersetzung analog EN/DE-Konvention — native-check
    // als Manual-Verify (RESEARCH §D.4).
    i18n.add_text(
        Locale::Cs,
        Key::VoluntaryHoursIstPerWeek,
        "Dobrovolné prům. / týden",
    );
    i18n.add_text(Locale::Cs, Key::VoluntaryHoursSoll, "Dobrovolné plán");
    i18n.add_text(Locale::Cs, Key::VoluntaryHoursDelta, "Dobrovolné rozdíl");
    i18n.add_text(
        Locale::Cs,
        Key::VoluntaryHoursFulfillment,
        "Dobrovolné plnění",
    );

    // ─── Phase 55: Ruční přeúčtování + HR-Alert (F3 + F5) ───────────────────
    // [ASSUMED] cs-Uebersetzung aus 55-UI-SPEC.md Copywriting-Contract.
    // HR-Alert-Banner.
    i18n.add_text(
        Locale::Cs,
        Key::RebookingAlertBannerText,
        "Stav hodin {balance} h při {voluntary} h dobrovolné práce \u{2014} vyrovnání možné.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::RebookingAlertBannerAction,
        "Zkontrolovat návrh \u{2192}",
    );
    // Suggestion-Modal.
    i18n.add_text(
        Locale::Cs,
        Key::RebookingSuggestionModalTitle,
        "Návrh přeúčtování",
    );
    i18n.add_text(Locale::Cs, Key::RebookingColIst, "Nyní");
    i18n.add_text(Locale::Cs, Key::RebookingColDann, "Poté");
    i18n.add_text(Locale::Cs, Key::RebookingRowBalance, "Stav hodin");
    i18n.add_text(
        Locale::Cs,
        Key::RebookingRowVoluntaryIst,
        "Dobrovolně skutečnost",
    );
    i18n.add_text(
        Locale::Cs,
        Key::RebookingRowVoluntarySoll,
        "Dobrovolně cíl",
    );
    i18n.add_text(
        Locale::Cs,
        Key::RebookingRowVoluntaryDelta,
        "Dobrovolně rozdíl",
    );
    i18n.add_text(
        Locale::Cs,
        Key::RebookingProposedHours,
        "Navržené přeúčtování: {hours} h",
    );
    i18n.add_text(Locale::Cs, Key::RebookingApprove, "Potvrdit");
    i18n.add_text(Locale::Cs, Key::RebookingReject, "Odmítnout");
    // Manual-Rebooking-Modal.
    i18n.add_text(
        Locale::Cs,
        Key::ManualRebookingModalTitle,
        "Ruční přeúčtování",
    );
    i18n.add_text(
        Locale::Cs,
        Key::RebookingManualTrigger,
        "Vytvořit přeúčtování",
    );
    i18n.add_text(Locale::Cs, Key::RebookingDirectionLabel, "Směr");
    i18n.add_text(
        Locale::Cs,
        Key::RebookingDirectionVolunteerToExtra,
        "Dobrovolně \u{2192} Placené",
    );
    i18n.add_text(
        Locale::Cs,
        Key::RebookingDirectionExtraToVolunteer,
        "Placené \u{2192} Dobrovolně",
    );
    i18n.add_text(Locale::Cs, Key::RebookingAmountLabel, "Množství (hodiny)");
    i18n.add_text(Locale::Cs, Key::RebookingWeekLabel, "Týden (KT)");
    i18n.add_text(Locale::Cs, Key::RebookingYearLabel, "Rok");
    i18n.add_text(
        Locale::Cs,
        Key::RebookingPreview,
        "{direction}: {hours} h v KT {week}/{year}",
    );
    i18n.add_text(
        Locale::Cs,
        Key::RebookingManualSubmit,
        "Vytvořit přeúčtování",
    );
    i18n.add_text(Locale::Cs, Key::RebookingCancel, "Zrušit");
    // Chyby / stavy.
    i18n.add_text(
        Locale::Cs,
        Key::RebookingErrorSlotTaken,
        "Pro tento týden již existuje přeúčtování. Zvolte prosím jiný týden.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::RebookingErrorAmount,
        "Množství musí být větší než 0.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::RebookingErrorGeneric,
        "Přeúčtování se nepodařilo dokončit.",
    );
    i18n.add_text(
        Locale::Cs,
        Key::RebookingSuggestionEmpty,
        "Žádný otevřený návrh.",
    );

    // VOL-LIST-01: Freiwilligen-Uebersicht unter dem Schichtplan
    i18n.add_text(Locale::Cs, Key::VolunteerOverviewTitle, "Dobrovolníci");

}
