use super::{I18n, Key, Locale};

pub fn add_i18n_de(i18n: &mut I18n<Key, Locale>) {
    i18n.add_locale(Locale::De);
    i18n.add_text(Locale::De, Key::Home, "Start");
    i18n.add_text(Locale::De, Key::About, "Über");

    // Add weekdays
    i18n.add_text(Locale::De, Key::Monday, "Montag");
    i18n.add_text(Locale::De, Key::Tuesday, "Dienstag");
    i18n.add_text(Locale::De, Key::Wednesday, "Mittwoch");
    i18n.add_text(Locale::De, Key::Thursday, "Donnerstag");
    i18n.add_text(Locale::De, Key::Friday, "Freitag");
    i18n.add_text(Locale::De, Key::Saturday, "Samstag");
    i18n.add_text(Locale::De, Key::Sunday, "Sonntag");

    // Top bar
    i18n.add_text(Locale::De, Key::Shiftplan, "Schichtplan");
    i18n.add_text(Locale::De, Key::Employees, "Mitarbeiter");
    i18n.add_text(Locale::De, Key::MyTime, "Zeitkonto");
    i18n.add_text(Locale::De, Key::YearOverview, "Jahresübersicht");
    i18n.add_text(Locale::De, Key::Logout, "Logout");
    i18n.add_text(Locale::De, Key::TopBarYouAreLabel, "Du bist");
    i18n.add_text(Locale::De, Key::TopBarAdminGroupLabel, "Verwaltung");

    // Shiftplan
    i18n.add_text(
        Locale::De,
        Key::ShiftplanCalendarWeek,
        "{week}/{year} - vom {date}",
    );
    i18n.add_text(Locale::De, Key::ShiftplanEditAs, "Du bearbeitest:");
    i18n.add_text(Locale::De, Key::ShiftplanYouAre, "Du bist ");
    i18n.add_text(
        Locale::De,
        Key::ConflictBookingsHeader,
        "Fehlerhafte Zuweisungen",
    );
    i18n.add_text(
        Locale::De,
        Key::PersonalCalendarExport,
        "Persönlichen Kalender exportieren (iCal)",
    );
    i18n.add_text(Locale::De, Key::PdfDownload, "PDF");
    i18n.add_text(
        Locale::De,
        Key::UnsufficientlyBookedCalendarExport,
        "Unterbesetzte Schichten Kalender exportieren (iCal)",
    );
    i18n.add_text(Locale::De, Key::WeekMessage, "Wochennachricht");
    i18n.add_text(Locale::De, Key::ShiftplanFilledOfNeed, "{filled}/{need}");
    i18n.add_text(Locale::De, Key::ShiftplanLastWeek, "Letzte Woche");
    i18n.add_text(
        Locale::De,
        Key::ShiftplanCellAddTitle,
        "Zu diesem Slot hinzufügen",
    );
    i18n.add_text(
        Locale::De,
        Key::ShiftplanCellRemoveTitle,
        "Aus diesem Slot entfernen",
    );
    i18n.add_text(
        Locale::De,
        Key::ShiftplanCreateTitle,
        "Schichtplan erstellen",
    );
    i18n.add_text(
        Locale::De,
        Key::ShiftplanEditTitle,
        "Schichtplan bearbeiten",
    );
    i18n.add_text(
        Locale::De,
        Key::ShiftplanDeleteConfirmTitle,
        "Schichtplan löschen",
    );
    i18n.add_text(
        Locale::De,
        Key::ShiftplanDeleteConfirmBody,
        "Soll Schichtplan {name} wirklich gelöscht werden? Dieser Vorgang kann nicht rückgängig gemacht werden.",
    );
    i18n.add_text(Locale::De, Key::ShiftplanIsPlanningLabel, "Nur Planung");

    // Booking log
    i18n.add_text(Locale::De, Key::BookingLogTitle, "Buchungsprotokoll");
    i18n.add_text(
        Locale::De,
        Key::BookingLogShow,
        "Buchungsprotokoll anzeigen",
    );
    i18n.add_text(
        Locale::De,
        Key::BookingLogHide,
        "Buchungsprotokoll ausblenden",
    );
    i18n.add_text(Locale::De, Key::BookingLogLoading, "Lädt...");
    i18n.add_text(Locale::De, Key::BookingLogDay, "Tag");
    i18n.add_text(Locale::De, Key::BookingLogName, "Name");
    i18n.add_text(Locale::De, Key::BookingLogTime, "Zeit");
    i18n.add_text(Locale::De, Key::BookingLogCreated, "Erstellt");
    i18n.add_text(Locale::De, Key::BookingLogCreatedBy, "Erstellt von");
    i18n.add_text(Locale::De, Key::BookingLogDeleted, "Gelöscht");
    i18n.add_text(Locale::De, Key::BookingLogDeletedBy, "Gelöscht von");
    i18n.add_text(Locale::De, Key::BookingLogFilterName, "Nach Name filtern");
    i18n.add_text(Locale::De, Key::BookingLogFilterDay, "Nach Tag filtern");
    i18n.add_text(
        Locale::De,
        Key::BookingLogFilterStatus,
        "Nach Status filtern",
    );
    i18n.add_text(
        Locale::De,
        Key::BookingLogFilterCreatedBy,
        "Nach Ersteller filtern",
    );
    i18n.add_text(Locale::De, Key::BookingLogFilterClear, "Filter löschen");
    i18n.add_text(Locale::De, Key::BookingLogFilterAll, "Alle");
    i18n.add_text(Locale::De, Key::BookingLogFilterActiveOnly, "Nur Aktive");
    i18n.add_text(
        Locale::De,
        Key::BookingLogFilterDeletedOnly,
        "Nur Gelöschte",
    );
    i18n.add_text(Locale::De, Key::BookingLogDeletedTag, "Gelöscht");
    i18n.add_text(
        Locale::De,
        Key::BookingNoInfo,
        "Keine Information verfügbar",
    );

    // Weekly overview page
    i18n.add_text(Locale::De, Key::WeeklyOverviewTitle, "Jahresübersicht");
    i18n.add_text(Locale::De, Key::PaidVolunteer, "Bezahlt / Ehrenamt");
    i18n.add_text(Locale::De, Key::Committed, "Ehrenamt zugesagt");
    i18n.add_text(
        Locale::De,
        Key::PaidCommittedVolunteer,
        "Bezahlt / Ehrenamt zugesagt / Ehrenamt",
    );
    i18n.add_text(
        Locale::De,
        Key::AvailableRequiredHours,
        "Verfügbar / Benötigt",
    );
    i18n.add_text(Locale::De, Key::MissingHours, "Differenz");
    i18n.add_text(Locale::De, Key::UnsavedChanges, "Ungespeicherte Änderungen");

    // Employee report
    i18n.add_text(Locale::De, Key::OverallHeading, "Gesamtansicht");
    i18n.add_text(
        Locale::De,
        Key::WorkingHoursPerWeekHeading,
        "Stunden pro Woche",
    );
    i18n.add_text(
        Locale::De,
        Key::WorkingHoursPerDayHeading,
        "Stunden pro Tag",
    );
    i18n.add_text(Locale::De, Key::ExtraHoursHeading, "Zusatzstunden");
    i18n.add_text(Locale::De, Key::WorkDetailsHeading, "Arbeitsverträge");

    i18n.add_text(Locale::De, Key::Balance, "Stundenkonto");
    i18n.add_text(Locale::De, Key::Required, "Soll");
    i18n.add_text(Locale::De, Key::Overall, "Gesamt");
    i18n.add_text(Locale::De, Key::CarryoverBalance, "Übertrag Vorjahr");
    i18n.add_text(Locale::De, Key::CategoryShiftplan, "Schichtplan");
    i18n.add_text(Locale::De, Key::CategoryExtraWork, "Zusatzarbeit");
    i18n.add_text(Locale::De, Key::CategoryVacation, "Urlaub");
    i18n.add_text(Locale::De, Key::CategoryVacationHours, "Urlaub (Stunden)");
    i18n.add_text(Locale::De, Key::CategoryVacationDays, "Urlaub");
    i18n.add_text(Locale::De, Key::CategorySickLeave, "Krank");
    i18n.add_text(Locale::De, Key::CategoryHolidays, "Feiertage");
    i18n.add_text(Locale::De, Key::CategoryUnavailable, "Nicht verfügbar");
    i18n.add_text(Locale::De, Key::CategoryUnpaidLeave, "Unbezahlter Urlaub");
    i18n.add_text(Locale::De, Key::CategoryVolunteerWork, "Ehrenamt");
    i18n.add_text(Locale::De, Key::CategoryCustom, "Sonstige");

    i18n.add_text(
        Locale::De,
        Key::CapPlannedHoursLabel,
        "Geplante Stunden auf Soll deckeln",
    );
    i18n.add_text(
        Locale::De,
        Key::CapPlannedHoursHelp,
        "Stunden über dem wöchentlichen Soll werden als Ehrenamt verbucht und beeinflussen das Stundenkonto nicht.",
    );

    i18n.add_text(Locale::De, Key::VacationDaysLabel, "Urlaubstage");
    i18n.add_text(Locale::De, Key::VacationCarryoverLabel, "Vorjahresurlaub");

    i18n.add_text(Locale::De, Key::ShowDetails, "Mehr");
    i18n.add_text(Locale::De, Key::HideDetails, "Weniger");

    i18n.add_text(Locale::De, Key::Hours, "Std.");
    i18n.add_text(Locale::De, Key::HoursShort, "Std");
    i18n.add_text(Locale::De, Key::Days, "Tage");

    i18n.add_text(Locale::De, Key::AddEntry, "Sonstige Stunden hinzufügen");
    i18n.add_text(
        Locale::De,
        Key::WorkHoursDescription,
        "(Arbeitsstunden, die nicht im Schichtplan enthalten sind)",
    );
    i18n.add_text(
        Locale::De,
        Key::UnavailableDescription,
        "(Stunden, die nicht das Zeitkonto beeinflussen aber dem Schichtplanner zeigen, dass du nicht verfügbar bist)",
    );
    i18n.add_text(Locale::De, Key::ActionsLabel, "Mehr");
    i18n.add_text(
        Locale::De,
        Key::ShowFullYearLabel,
        "Bericht des vollständigen Jahres",
    );
    i18n.add_text(
        Locale::De,
        Key::ShowUntilNowLabel,
        "Bericht bis zur heutigen Woche",
    );
    i18n.add_text(
        Locale::De,
        Key::AddWorkDetailsLabel,
        "Arbeitvertrag hinzufügen",
    );
    i18n.add_text(
        Locale::De,
        Key::CurrentWeekNote,
        "Nur Daten bis zur aktuellen Woche werden angezeigt.",
    );

    // Add extra hours form
    i18n.add_text(
        Locale::De,
        Key::AddExtraHoursFormTitle,
        "Extra Stunden hinzufügen",
    );
    i18n.add_text(
        Locale::De,
        Key::EditExtraHoursFormTitle,
        "Eintrag bearbeiten",
    );
    i18n.add_text(Locale::De, Key::EditExtraHourLabel, "Bearbeiten");
    i18n.add_text(
        Locale::De,
        Key::ExtraHoursConflictNotice,
        "Eintrag wurde inzwischen geändert. Die Daten wurden aktualisiert. Bitte erneut versuchen.",
    );
    i18n.add_text(Locale::De, Key::AmountOfHours, "Anzahl der Stunden");
    i18n.add_text(Locale::De, Key::AmountOfDays, "Anzahl der Tage");
    i18n.add_text(Locale::De, Key::Category, "Kategorie");
    i18n.add_text(Locale::De, Key::Description, "Beschreibung");
    i18n.add_text(Locale::De, Key::When, "Wann");
    i18n.add_text(Locale::De, Key::Submit, "Hinzufügen");
    i18n.add_text(Locale::De, Key::Cancel, "Abbrechen");
    i18n.add_text(Locale::De, Key::ErrorBannerDismiss, "Fehler schließen");

    i18n.add_text(
        Locale::De,
        Key::AddExtraHoursChoiceTitle,
        "Bitte Kategorie auswählen",
    );
    i18n.add_text(Locale::De, Key::AddVacationTitle, "Urlaub hinzufügen");
    i18n.add_text(Locale::De, Key::AddHolidaysTitle, "Feiertag hinzufügen");
    i18n.add_text(
        Locale::De,
        Key::AddSickLeaveTitle,
        "Krankheitstage hinzufügen",
    );
    i18n.add_text(Locale::De, Key::WeekLabel, "Woche");
    i18n.add_text(Locale::De, Key::FullWeekLabel, "Ganze Woche");

    // Non-prod warnings
    i18n.add_text(
        Locale::De,
        Key::NonProdWarning,
        "Das ist nur eine Seite zum Testen❗",
    );
    i18n.add_text(Locale::De, Key::NonProdWarningDetails,
        "Diese Seite darf nicht produktiv genutzt werden! Sie kann Bugs enthalten und Daten können jederzeit zurückgesetzt werden und verloren gehen!");

    // Not authenticated page
    i18n.add_text(Locale::De, Key::WelcomeTitle, "Willkommen zu Shifty!");
    i18n.add_text(Locale::De, Key::PleaseLogin, "Hier klicken zum Einloggen.");
    i18n.add_text(
        Locale::De,
        Key::PleaseChoose,
        "Bitte wähle eine Ansicht von der oberen Leiste.",
    );

    // Employee work details form
    i18n.add_text(
        Locale::De,
        Key::AddWorkDetailsFormTitle,
        "Arbeitsvertrag von {name}",
    );
    i18n.add_text(Locale::De, Key::FromLabel, "Von");
    i18n.add_text(Locale::De, Key::ToLabel, "Bis");
    i18n.add_text(Locale::De, Key::WorkdaysLabel, "Wochentage");
    i18n.add_text(
        Locale::De,
        Key::WorkdaysHelp,
        "Die Tage, an denen die Person in der Regel arbeitet.",
    );
    i18n.add_text(
        Locale::De,
        Key::ExpectedHoursPerWeekLabel,
        "Wochenarbeitsstunden",
    );
    i18n.add_text(
        Locale::De,
        Key::ExpectedHoursPerWeekHelp,
        "Wie viele Sollstunden pro Woche.",
    );
    i18n.add_text(Locale::De, Key::ExpectedHours, "Sollstunden");
    i18n.add_text(Locale::De, Key::DaysPerWeekLabel, "Arbeitstage pro Woche");
    i18n.add_text(
        Locale::De,
        Key::DaysPerWeekHelp,
        "An wie vielen Tagen die Person in der Regel reinkommt.",
    );
    i18n.add_text(
        Locale::De,
        Key::VacationEntitlementsPerYearLabel,
        "Urlaubsanspruch im Jahr",
    );
    i18n.add_text(
        Locale::De,
        Key::VacationEntitlementsPerYearHelp,
        "Der gesamte Jahresurlaub laut Vertrag im Jahr.",
    );
    i18n.add_text(Locale::De, Key::DynamicHourLabel, "Dynamische Stunden");
    i18n.add_text(
        Locale::De,
        Key::DynamicHourHelp,
        "Das Soll entspricht immer den geleisteten Stunden \u{2014} ideal, wenn die Person nach Stunden bezahlt wird.",
    );
    i18n.add_text(Locale::De, Key::HolidaysInHoursLabel, "Feiertag in Stunden");
    i18n.add_text(
        Locale::De,
        Key::WorkdaysInHoursLabel,
        "Arbeitstag in Stunden",
    );

    // Slot edit
    i18n.add_text(Locale::De, Key::SlotEditTitle, "Slot bearbeiten");
    i18n.add_text(Locale::De, Key::SlotNewTitle, "Neuen Slot erstellen");
    i18n.add_text(
        Locale::De,
        Key::SlotEditExplanation,
        "Diese Änderungen werden ab der Kalenderwoche {week}/{year} angewendet.  Vorherige Woche bleiben unverändert.",
    );
    i18n.add_text(
        Locale::De,
        Key::SlotEditValidUntilExplanation,
        "Die Änderungen werden nur bis zum {date} angewendet.  Nachfolgende Wochen bleiben unverändert.",
    );
    i18n.add_text(Locale::De, Key::MinPersonsLabel, "Benötigte Personen");
    i18n.add_text(Locale::De, Key::WeekdayLabel, "Wochentag");
    i18n.add_text(Locale::De, Key::SaveLabel, "Speichern");
    i18n.add_text(Locale::De, Key::CancelLabel, "Abbrechen");
    i18n.add_text(Locale::De, Key::SlotEditSaveError, "Fehler beim Speichern");
    i18n.add_text(Locale::De, Key::SlotEditModeScopeLabel, "Geltungsbereich");
    i18n.add_text(
        Locale::De,
        Key::SlotEditModeFromThisWeek,
        "Ab dieser Woche (Standard)",
    );
    i18n.add_text(Locale::De, Key::SlotEditModeThisWeekOnly, "Nur diese Woche");
    i18n.add_text(
        Locale::De,
        Key::SlotEditModeThisWeekOnlyHint,
        "Die Änderungen gelten ausschließlich für Kalenderwoche {week}/{year}. Ab der Folgewoche werden die ursprünglichen Slot-Werte automatisch wiederhergestellt.",
    );

    // Custom extra hours management
    i18n.add_text(
        Locale::De,
        Key::CustomExtraHoursManagement,
        "Verwaltung benutzerdefinierter Zusatzstunden",
    );
    i18n.add_text(Locale::De, Key::Name, "Name");
    i18n.add_text(Locale::De, Key::ModifiesBalance, "Ändert Saldo");
    i18n.add_text(Locale::De, Key::Actions, "Aktionen");
    i18n.add_text(Locale::De, Key::AddNew, "Neu hinzufügen");
    i18n.add_text(Locale::De, Key::Save, "Speichern");
    i18n.add_text(Locale::De, Key::Create, "Erstellen");
    i18n.add_text(Locale::De, Key::Edit, "Bearbeiten");
    i18n.add_text(Locale::De, Key::Delete, "Löschen");
    i18n.add_text(Locale::De, Key::ConfirmDelete, "Löschen bestätigen");

    // Billing period management
    i18n.add_text(Locale::De, Key::BillingPeriods, "Abrechnungszeiträume");
    i18n.add_text(
        Locale::De,
        Key::BillingPeriodDetails,
        "Abrechnungszeitraum Details",
    );
    i18n.add_text(
        Locale::De,
        Key::CreateNewBillingPeriod,
        "➕ Neuen Abrechnungszeitraum erstellen",
    );
    i18n.add_text(Locale::De, Key::BillingPeriod, "Abrechnungszeitraum");
    i18n.add_text(Locale::De, Key::StartDate, "Startdatum");
    i18n.add_text(Locale::De, Key::EndDate, "Enddatum");
    i18n.add_text(Locale::De, Key::CreatedAt, "Erstellt am");
    i18n.add_text(Locale::De, Key::CreatedBy, "Erstellt von");
    i18n.add_text(Locale::De, Key::DeletedAt, "Gelöscht am");
    i18n.add_text(Locale::De, Key::DeletedBy, "Gelöscht von");
    i18n.add_text(Locale::De, Key::Active, "Aktiv");
    i18n.add_text(Locale::De, Key::Deleted, "Gelöscht");
    i18n.add_text(Locale::De, Key::SalesPersons, "Verkäufer");
    i18n.add_text(Locale::De, Key::BasicInformation, "Grundinformationen");
    i18n.add_text(
        Locale::De,
        Key::LoadingBillingPeriods,
        "Lade Abrechnungszeiträume...",
    );
    i18n.add_text(
        Locale::De,
        Key::LoadingBillingPeriodDetails,
        "Lade Abrechnungszeitraum Details...",
    );
    i18n.add_text(
        Locale::De,
        Key::CreateBillingPeriod,
        "Abrechnungszeitraum erstellen",
    );
    i18n.add_text(Locale::De, Key::Period, "Zeitraum");
    i18n.add_text(
        Locale::De,
        Key::NoSalesPersonsInBillingPeriod,
        "Keine Verkäufer in diesem Abrechnungszeitraum.",
    );
    i18n.add_text(
        Locale::De,
        Key::SalesPersonsIncluded,
        "{count} Verkäufer enthalten",
    );
    i18n.add_text(
        Locale::De,
        Key::FilterSalesPersonsByName,
        "Verkäufer nach Name filtern...",
    );
    i18n.add_text(
        Locale::De,
        Key::NoSalesPersonsMatchFilter,
        "Keine Verkäufer entsprechen dem Filter '{filter}'.",
    );
    i18n.add_text(Locale::De, Key::ShowActive, "Aktiv");
    i18n.add_text(Locale::De, Key::ShowInactive, "Inaktive anzeigen");
    i18n.add_text(Locale::De, Key::ShowPaid, "Bezahlt");
    i18n.add_text(Locale::De, Key::ShowUnpaid, "Unbezahlte anzeigen");
    i18n.add_text(Locale::De, Key::CommittedVoluntaryLabel, "Ehrenamt-Zusage (h)");
    i18n.add_text(
        Locale::De,
        Key::CommittedVoluntaryHelp,
        "Zugesagte Ehrenamt-Stunden.",
    );
    i18n.add_text(Locale::De, Key::EmployeesShowAll, "alle");
    i18n.add_text(Locale::De, Key::Values, "Werte");
    i18n.add_text(Locale::De, Key::Delta, "Unterschied");
    i18n.add_text(Locale::De, Key::YtdFrom, "YTD Von");
    i18n.add_text(Locale::De, Key::YtdTo, "YTD Bis");
    i18n.add_text(Locale::De, Key::FullYear, "Ganzes Jahr");
    i18n.add_text(
        Locale::De,
        Key::InvalidBillingPeriodId,
        "Ungültige Abrechnungszeitraum ID",
    );
    i18n.add_text(Locale::De, Key::SelectEndDateForNewBillingPeriod, "Wählen Sie das Enddatum für den neuen Abrechnungszeitraum. Das Startdatum wird automatisch berechnet.");

    // Text templates
    i18n.add_text(Locale::De, Key::TextTemplateManagement, "Textvorlagen");
    i18n.add_text(Locale::De, Key::TemplateEngine, "Template-Engine");
    i18n.add_text(Locale::De, Key::TemplateEngineTera, "Tera");
    i18n.add_text(Locale::De, Key::TemplateEngineMiniJinja, "MiniJinja");
    i18n.add_text(Locale::De, Key::TemplateType, "Vorlagentyp");
    i18n.add_text(Locale::De, Key::TemplateText, "Vorlagentext");
    i18n.add_text(Locale::De, Key::AddNewTemplate, "Neue Vorlage hinzufügen");
    i18n.add_text(Locale::De, Key::EditTemplate, "Vorlage bearbeiten");
    i18n.add_text(
        Locale::De,
        Key::CustomReports,
        "Benutzerdefinierte Berichte",
    );
    i18n.add_text(Locale::De, Key::GenerateReport, "Bericht generieren");
    i18n.add_text(Locale::De, Key::SelectTemplate, "Vorlage auswählen");
    i18n.add_text(Locale::De, Key::GeneratingReport, "Generiere...");
    i18n.add_text(Locale::De, Key::GeneratedReport, "Generierter Bericht");
    i18n.add_text(Locale::De, Key::CreateNewTemplate, "Neue Vorlage erstellen");
    i18n.add_text(Locale::De, Key::Saving, "Speichere...");
    i18n.add_text(Locale::De, Key::TemplateName, "Vorlagenname");

    // User management
    i18n.add_text(Locale::De, Key::UserManagement, "Benutzerverwaltung");
    i18n.add_text(Locale::De, Key::UserDetails, "Benutzer Details");
    i18n.add_text(Locale::De, Key::SalesPersonDetails, "Verkäufer Details");
    i18n.add_text(Locale::De, Key::Users, "Benutzer");
    i18n.add_text(Locale::De, Key::UsersCount, "{count} Benutzer");
    i18n.add_text(Locale::De, Key::SalesPersonsCount, "{count} Personen");
    i18n.add_text(Locale::De, Key::NoUsersFound, "Keine Benutzer gefunden");
    i18n.add_text(
        Locale::De,
        Key::AddFirstUserBelow,
        "Fügen Sie Ihren ersten Benutzer unten hinzu",
    );
    i18n.add_text(
        Locale::De,
        Key::NoSalesPersonsFound,
        "Keine Verkäufer gefunden",
    );
    i18n.add_text(
        Locale::De,
        Key::CreateFirstSalesPersonBelow,
        "Erstellen Sie Ihren ersten Verkäufer unten",
    );
    i18n.add_text(Locale::De, Key::DeleteUser, "Benutzer löschen");
    i18n.add_text(Locale::De, Key::AddNewUser, "Neuen Benutzer hinzufügen");
    i18n.add_text(Locale::De, Key::CreateUser, "Benutzer erstellen");
    i18n.add_text(
        Locale::De,
        Key::CreateNewSalesPerson,
        "Neuen Verkäufer erstellen",
    );
    i18n.add_text(
        Locale::De,
        Key::ManageRolesAndPermissions,
        "Rollen und Berechtigungen für diesen Benutzer verwalten.",
    );
    i18n.add_text(Locale::De, Key::RoleAssignments, "Rollenzuweisungen");
    i18n.add_text(Locale::De, Key::RolesCount, "{assigned} von {total} Rollen");
    i18n.add_text(Locale::De, Key::NoRolesAvailable, "Keine Rollen verfügbar");
    i18n.add_text(
        Locale::De,
        Key::ContactAdministratorForRoles,
        "Wenden Sie sich an Ihren Administrator, um Rollen einzurichten",
    );
    i18n.add_text(
        Locale::De,
        Key::BackToUserManagement,
        "Zurück zur Benutzerverwaltung",
    );
    i18n.add_text(Locale::De, Key::ShiftplanColor, "Schichtplan Farbe");
    i18n.add_text(Locale::De, Key::ColorPreview, "Farbvorschau");
    i18n.add_text(Locale::De, Key::Settings, "Einstellungen");
    i18n.add_text(
        Locale::De,
        Key::ThisPersonReceivesPayment,
        "Diese Person erhält Bezahlung",
    );
    i18n.add_text(
        Locale::De,
        Key::ThisPersonIsInactive,
        "Diese Person ist inaktiv",
    );
    i18n.add_text(Locale::De, Key::UserAccount, "Benutzerkonto");
    i18n.add_text(
        Locale::De,
        Key::ConnectUserAccount,
        "Benutzerkonto verbinden",
    );
    // User invitations
    i18n.add_text(Locale::De, Key::UserInvitations, "Benutzereinladungen");
    i18n.add_text(
        Locale::De,
        Key::UserInvitationsLoadError,
        "Einladungen konnten nicht geladen werden. Details siehe Fehleranzeige.",
    );
    i18n.add_text(Locale::De, Key::GenerateInvitation, "Einladung erstellen");
    i18n.add_text(Locale::De, Key::InvitationLink, "Einladungslink");
    i18n.add_text(Locale::De, Key::RevokeInvitation, "Widerrufen");
    i18n.add_text(Locale::De, Key::RevokeSession, "Sitzung widerrufen");
    i18n.add_text(Locale::De, Key::InvitationStatus, "Status");
    i18n.add_text(Locale::De, Key::ExpirationHours, "Gültigkeit (Stunden)");
    i18n.add_text(Locale::De, Key::CopyToClipboard, "Kopieren");
    i18n.add_text(Locale::De, Key::InvitationCopied, "Kopiert!");
    i18n.add_text(Locale::De, Key::Valid, "Gültig");
    i18n.add_text(Locale::De, Key::Expired, "Abgelaufen");
    i18n.add_text(Locale::De, Key::Redeemed, "Eingelöst");
    i18n.add_text(Locale::De, Key::SessionRevoked, "Sitzung widerrufen");
    i18n.add_text(
        Locale::De,
        Key::NoInvitationsFound,
        "Keine Einladungen gefunden",
    );
    i18n.add_text(
        Locale::De,
        Key::GenerateFirstInvitation,
        "Erste Einladung unten erstellen",
    );
    i18n.add_text(Locale::De, Key::InvitationsCount, "{count} Einladungen");
    i18n.add_text(
        Locale::De,
        Key::GenerateNewInvitation,
        "Neue Einladung erstellen",
    );
    i18n.add_text(
        Locale::De,
        Key::OptionalExpirationHours,
        "Gültigkeit (Stunden)",
    );
    i18n.add_text(Locale::De, Key::SaveChanges, "Änderungen speichern");
    i18n.add_text(
        Locale::De,
        Key::LoadingSalesPersonDetails,
        "Lade Verkäufer Details...",
    );
    i18n.add_text(
        Locale::De,
        Key::SalesPersonSavedSuccessfully,
        "Verkäufer erfolgreich gespeichert!",
    );
    i18n.add_text(
        Locale::De,
        Key::EditSalesPersonInformation,
        "Verkäufer Informationen bearbeiten",
    );
    i18n.add_text(
        Locale::De,
        Key::CreateNewSalesPersonTitle,
        "Neuen Verkäufer erstellen",
    );
    i18n.add_text(Locale::De, Key::Paid, "Bezahlt");
    i18n.add_text(Locale::De, Key::Volunteer, "Ehrenamt");
    i18n.add_text(Locale::De, Key::Inactive, "Inaktiv");
    i18n.add_text(Locale::De, Key::Login, "Anmelden");
    i18n.add_text(Locale::De, Key::LogoutUser, "Abmelden {user}");
    i18n.add_text(Locale::De, Key::ShiftplanReport, "Schichtplan Bericht");
    i18n.add_text(
        Locale::De,
        Key::GenerateShiftplanReport,
        "Schichtplan Bericht generieren",
    );
    i18n.add_text(
        Locale::De,
        Key::ShiftplanReportGenerated,
        "Schichtplan Bericht generiert",
    );
    i18n.add_text(
        Locale::De,
        Key::CopyToClipboard,
        "In Zwischenablage kopieren",
    );
    i18n.add_text(
        Locale::De,
        Key::CopiedToClipboard,
        "In Zwischenablage kopiert!",
    );
    i18n.add_text(
        Locale::De,
        Key::CopyFailed,
        "Fehler beim Kopieren in die Zwischenablage",
    );

    // Delete billing period
    i18n.add_text(Locale::De, Key::DeleteBillingPeriod, "Löschen");
    i18n.add_text(Locale::De, Key::ConfirmDeleteBillingPeriod, "Möchten Sie den Abrechnungszeitraum {period} wirklich löschen? Diese Aktion kann nicht rückgängig gemacht werden.");
    i18n.add_text(
        Locale::De,
        Key::DeleteBillingPeriodError,
        "Fehler beim Löschen des Abrechnungszeitraums: {error}",
    );

    // My Shifts page
    i18n.add_text(Locale::De, Key::MyShifts, "Meine Schichten");
    i18n.add_text(
        Locale::De,
        Key::NoShiftsFound,
        "Keine Schichten für diesen Zeitraum gefunden.",
    );

    // Day view
    i18n.add_text(Locale::De, Key::ViewModeWeek, "Woche");
    i18n.add_text(Locale::De, Key::ViewModeDay, "Tag");

    // Weekly overview chart
    i18n.add_text(Locale::De, Key::ChartRequiredHours, "Sollstunden");
    i18n.add_text(Locale::De, Key::PreviousYear, "Vorheriges Jahr");
    i18n.add_text(Locale::De, Key::NextYear, "Nächstes Jahr");
    i18n.add_text(Locale::De, Key::WeekShort, "KW");

    // Shiftplan assignments
    i18n.add_text(
        Locale::De,
        Key::ShiftplanAssignments,
        "Schichtplan-Zuweisungen",
    );
    i18n.add_text(
        Locale::De,
        Key::ShiftplanAssignmentsInfo,
        "Keine Auswahl bedeutet, dass diese Person in allen Schichtplänen gebucht werden kann.",
    );
    i18n.add_text(Locale::De, Key::PermissionLevelAvailable, "Verfuegbar");
    i18n.add_text(Locale::De, Key::PermissionLevelPlannerOnly, "Nur Planer");
    i18n.add_text(
        Locale::De,
        Key::BookingForbidden,
        "Diese Person ist für diesen Schichtplan nicht berechtigt.",
    );

    // Employees page
    i18n.add_text(Locale::De, Key::SearchPlaceholder, "Suchen…");
    i18n.add_text(Locale::De, Key::OtherHours, "Sonstige Stunden");
    i18n.add_text(Locale::De, Key::More, "Mehr");
    i18n.add_text(Locale::De, Key::BackToList, "Zurück");
    i18n.add_text(Locale::De, Key::HoursUnderTarget, "unter Soll");
    i18n.add_text(Locale::De, Key::HoursOverTarget, "über Soll");
    i18n.add_text(Locale::De, Key::TargetReached, "Soll erreicht");

    // User management page
    i18n.add_text(Locale::De, Key::ColumnLinkedUser, "Verknüpfter Benutzer");
    i18n.add_text(
        Locale::De,
        Key::ColumnLinkedSalesPerson,
        "Verknüpfter Verkäufer",
    );
    i18n.add_text(Locale::De, Key::ColumnRoles, "Rollen");
    i18n.add_text(Locale::De, Key::ColumnType, "Typ");
    i18n.add_text(Locale::De, Key::Unlinked, "—");
    i18n.add_text(Locale::De, Key::DeleteUserConfirmTitle, "Benutzer löschen");
    i18n.add_text(
        Locale::De,
        Key::DeleteUserConfirmBody,
        "Soll Benutzer {username} wirklich gelöscht werden? Dieser Vorgang kann nicht rückgängig gemacht werden.",
    );

    // Personen-Verzeichnis (Phase 62)
    i18n.add_text(Locale::De, Key::ColumnUsername, "Benutzername");
    i18n.add_text(Locale::De, Key::PersonKindLinked, "Verknüpft");
    i18n.add_text(Locale::De, Key::PersonKindSalesPersonOnly, "Nur Verkäufer");
    i18n.add_text(Locale::De, Key::PersonKindUserOnly, "Nur Benutzer");
    i18n.add_text(Locale::De, Key::PersonDirectorySearchEmptyHeading, "Keine Treffer");
    i18n.add_text(
        Locale::De,
        Key::PersonDirectorySearchEmptyBody,
        "Anderen Namen oder Benutzernamen versuchen.",
    );

    // Personen-Detailansicht (Phase 63)
    // Seitenrahmen
    i18n.add_text(
        Locale::De,
        Key::PersonDetailLinkedNote,
        "Verknüpft — Verkäufer und Benutzer teilen sich diesen Eintrag.",
    );
    i18n.add_text(Locale::De, Key::PersonDetailNotFound, "Dieser Eintrag existiert nicht mehr.");

    // Anlege-Dialog (D-63-03: der eine Anlege-Einstieg, zugleich Dialogtitel)
    i18n.add_text(Locale::De, Key::CreatePersonEntry, "Eintrag anlegen");
    i18n.add_text(Locale::De, Key::CreatePersonEntryDisplayName, "Anzeigename");
    i18n.add_text(Locale::De, Key::CreatePersonEntryWantsLogin, "Bekommt ein Login");
    i18n.add_text(
        Locale::De,
        Key::CreatePersonEntryWantsSalesPerson,
        "Bekommt einen Verkäufer-Datensatz",
    );
    i18n.add_text(
        Locale::De,
        Key::CreatePersonEntryValidationHint,
        "Mindestens ein Login oder ein Verkäufer-Datensatz ist nötig.",
    );
    i18n.add_text(Locale::De, Key::CreatePersonEntrySubmit, "Anlegen");

    // Facet-Add (PADM-03, D-63-02: woertliche Seed-Benennung)
    i18n.add_text(Locale::De, Key::AddLoginToEntry, "Login hinzufügen");
    i18n.add_text(Locale::De, Key::AddSalesPersonToEntry, "Person hinzufügen");

    // Missing-Facet-Karte
    i18n.add_text(Locale::De, Key::MissingLoginHeading, "Noch kein Login");
    i18n.add_text(Locale::De, Key::MissingLoginBody, "Dieser Eintrag hat noch kein Benutzerkonto.");
    i18n.add_text(Locale::De, Key::MissingSalesPersonHeading, "Noch kein Verkäufer-Datensatz");
    i18n.add_text(
        Locale::De,
        Key::MissingSalesPersonBody,
        "Dieser Eintrag hat noch keinen Verkäufer-Datensatz.",
    );

    // Kandidaten-Picker (PADM-04, D-63-02)
    i18n.add_text(Locale::De, Key::LinkExistingUser, "Bestehenden Benutzer verknüpfen");
    i18n.add_text(Locale::De, Key::LinkExistingSalesPerson, "Bestehenden Verkäufer verknüpfen");
    i18n.add_text(
        Locale::De,
        Key::CandidatePickerEmptyUser,
        "Keine unverknüpften Benutzerkonten verfügbar.",
    );
    i18n.add_text(
        Locale::De,
        Key::CandidatePickerEmptySalesPerson,
        "Keine unverknüpften Verkäufer verfügbar.",
    );
    i18n.add_text(Locale::De, Key::LinkCandidateConfirm, "Verknüpfen");
    i18n.add_text(
        Locale::De,
        Key::PersonLinkConflict,
        "Dieses Ziel wurde inzwischen bereits verknüpft. Die Liste wird aktualisiert.",
    );

    // Verknuepfung loesen (D-63-05: harmlos und umkehrbar)
    i18n.add_text(Locale::De, Key::UnlinkAction, "Verknüpfung lösen");
    i18n.add_text(Locale::De, Key::UnlinkConfirmTitle, "Verknüpfung lösen?");
    i18n.add_text(
        Locale::De,
        Key::UnlinkConfirmBody,
        "{name} wird in zwei getrennte Einträge aufgeteilt: einen für den Verkäufer, einen für den Benutzer. Beide bleiben vollständig erhalten.",
    );

    // Login loeschen (Hard Delete)
    i18n.add_text(Locale::De, Key::DeleteLoginAction, "Login löschen");
    i18n.add_text(Locale::De, Key::DeleteLoginConfirmTitle, "Login löschen?");
    i18n.add_text(
        Locale::De,
        Key::DeleteLoginConfirmBody,
        "Login, Rollen und offene Einladungen werden endgültig gelöscht.",
    );

    // Verkaeufer loeschen (Soft Delete, D-63-06)
    i18n.add_text(Locale::De, Key::DeleteSalesPersonAction, "Verkäufer löschen");
    i18n.add_text(Locale::De, Key::DeleteSalesPersonConfirmTitle, "Verkäufer löschen?");
    i18n.add_text(
        Locale::De,
        Key::DeleteSalesPersonConfirmBody,
        "Schichten, Stundenkonto und Abrechnungs-Historie bleiben in der Datenbank erhalten, verschwinden aber aus allen Ansichten.",
    );
    i18n.add_text(
        Locale::De,
        Key::DeleteSalesPersonConfirmHint,
        "Alternative: {name} über „inaktiv setzen“ aus der Planung nehmen, ohne die Historie zu entfernen.",
    );

    // Gemeinsame Zusaetze beider Loesch-Bestaetigungen
    i18n.add_text(
        Locale::De,
        Key::DeleteConfirmIrreversible,
        "Das kann nicht rückgängig gemacht werden.",
    );
    i18n.add_text(
        Locale::De,
        Key::DeleteConfirmLastFacet,
        "Das ist die einzige verbleibende Ausprägung dieses Eintrags — nach dem Löschen verschwindet der Eintrag vollständig aus der Liste.",
    );

    // Working-hours mini overview (cards / table layout toggle)
    i18n.add_text(Locale::De, Key::WorkingHoursLayoutCards, "Karten");
    i18n.add_text(Locale::De, Key::WorkingHoursLayoutTable, "Tabelle");
    i18n.add_text(Locale::De, Key::WorkingHoursTableEmployee, "Mitarbeiter");
    i18n.add_text(Locale::De, Key::WorkingHoursTableActual, "Ist");
    i18n.add_text(Locale::De, Key::WorkingHoursTableTarget, "Soll");
    i18n.add_text(Locale::De, Key::WorkingHoursTableUtilization, "Auslastung");
    i18n.add_text(Locale::De, Key::WorkingHoursTableTotal, "Summe");

    // Absence management (Phase 8)
    i18n.add_text(Locale::De, Key::AbsencePageTitle, "Abwesenheiten");
    i18n.add_text(
        Locale::De,
        Key::AbsencePageSubtitle,
        "Urlaub, Krankheit und unbezahlte Freistellung als Zeiträume. Stunden pro Tag werden aus dem gültigen Arbeitsvertrag abgeleitet.",
    );
    i18n.add_text(Locale::De, Key::AbsenceMenuLabel, "Abwesenheiten");
    i18n.add_text(Locale::De, Key::AbsenceNewBtn, "Neue Abwesenheit");
    i18n.add_text(Locale::De, Key::AbsenceModalCreateBtn, "Anlegen");
    i18n.add_text(Locale::De, Key::AbsenceModalSaveBtn, "Speichern");
    i18n.add_text(Locale::De, Key::AbsenceModalCancelBtn, "Abbrechen");
    i18n.add_text(Locale::De, Key::AbsenceModalDeleteBtn, "Löschen");
    i18n.add_text(Locale::De, Key::AbsenceEmptyFilterHeading, "Keine Treffer");
    i18n.add_text(
        Locale::De,
        Key::AbsenceEmptyFilterBody,
        "Keine Abwesenheiten passen zum aktuellen Filter. Filter zurücksetzen oder neue Abwesenheit anlegen.",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceEmptySelfHeading,
        "Noch keine Abwesenheiten",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceEmptySelfBody,
        "Lege deine erste Abwesenheit an (Urlaub, Krankheit oder unbezahlte Freistellung).",
    );
    i18n.add_text(Locale::De, Key::AbsenceFieldEmployee, "Mitarbeiter");
    i18n.add_text(Locale::De, Key::AbsenceFieldCategory, "Kategorie");
    i18n.add_text(Locale::De, Key::AbsenceFieldFrom, "Von");
    i18n.add_text(Locale::De, Key::AbsenceFieldTo, "Bis (inklusiv)");
    i18n.add_text(Locale::De, Key::AbsenceFieldDescription, "Beschreibung");
    i18n.add_text(
        Locale::De,
        Key::AbsenceFieldDescriptionHint,
        "Optional — z. B. Reiseziel oder Anmerkung.",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceModalCreateSubtitle,
        "Ganztägiger Zeitraum. Stunden werden aus dem Vertrag abgeleitet.",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceModalEditSubtitle,
        "Änderungen werden mit optimistischem Locking gespeichert.",
    );
    i18n.add_text(Locale::De, Key::AbsencePreviewHeader, "Vorschau");
    i18n.add_text(
        Locale::De,
        Key::AbsencePreviewFooter,
        "Feiertage im Bereich werden mit 0 h verrechnet. Stunden pro Tag stammen aus dem am jeweiligen Tag gültigen Arbeitsvertrag.",
    );
    i18n.add_text(Locale::De, Key::AbsenceCategoryVacation, "Urlaub");
    i18n.add_text(Locale::De, Key::AbsenceCategorySickLeave, "Krankheit");
    i18n.add_text(Locale::De, Key::AbsenceCategoryUnpaidLeave, "Unbezahlt");
    i18n.add_text(Locale::De, Key::AbsenceFilterCategoryLabel, "Kategorie");
    i18n.add_text(Locale::De, Key::AbsenceFilterCategoryAll, "Alle");
    i18n.add_text(Locale::De, Key::AbsenceFilterPersonLabel, "Person");
    i18n.add_text(Locale::De, Key::AbsenceFilterPersonAll, "Alle Personen");
    i18n.add_text(Locale::De, Key::AbsenceGroupEmployees, "Angestellte");
    i18n.add_text(Locale::De, Key::AbsenceGroupVolunteers, "Ehrenamtliche");
    i18n.add_text(Locale::De, Key::AbsenceFilterStatusLabel, "Status");
    i18n.add_text(Locale::De, Key::AbsenceFilterStatusAll, "Alle");
    i18n.add_text(Locale::De, Key::AbsenceStatusActive, "Aktiv");
    i18n.add_text(Locale::De, Key::AbsenceStatusPlanned, "Geplant");
    i18n.add_text(Locale::De, Key::AbsenceStatusFinished, "Beendet");
    i18n.add_text(Locale::De, Key::AbsenceColEmployee, "Mitarbeiter");
    i18n.add_text(Locale::De, Key::AbsenceColRange, "Zeitraum");
    i18n.add_text(Locale::De, Key::AbsenceColCategory, "Kategorie");
    i18n.add_text(Locale::De, Key::AbsenceColStatus, "Status");
    i18n.add_text(Locale::De, Key::AbsenceColWarnings, "Hinweise");
    i18n.add_text(Locale::De, Key::AbsenceDayUnit, "Tag");
    i18n.add_text(Locale::De, Key::AbsenceDaysUnit, "Tage");
    i18n.add_text(Locale::De, Key::AbsenceOneWeek, "1 Woche");
    i18n.add_text(
        Locale::De,
        Key::VacationEntitlementHero,
        "Urlaubsanspruch {year}",
    );
    i18n.add_text(Locale::De, Key::VacationDaysRemaining, "Tage verbleibend");
    i18n.add_text(Locale::De, Key::VacationCardSelfTitle, "Dein Urlaubskonto");
    i18n.add_text(
        Locale::De,
        Key::VacationCardSelfSubtitle,
        "Anspruch aus Vertrag + Übertrag aus dem Vorjahr.",
    );
    i18n.add_text(
        Locale::De,
        Key::VacationCardTeamTitle,
        "Urlaubsanspruch Team · {count} Personen",
    );
    i18n.add_text(
        Locale::De,
        Key::VacationCardTeamSubtitle,
        "Summe über alle bezahlten Mitarbeiter.",
    );
    i18n.add_text(Locale::De, Key::VacationStatContract, "Vertrag");
    i18n.add_text(
        Locale::De,
        Key::VacationStatCarryover,
        "Übertrag '{year-1}'",
    );
    i18n.add_text(Locale::De, Key::VacationStatUsed, "Genommen");
    i18n.add_text(Locale::De, Key::VacationStatPending, "Beantragt");
    i18n.add_text(Locale::De, Key::VacationStatRemaining, "Verbleibend");
    i18n.add_text(Locale::De, Key::VacationOffsetComputedLabel, "berechnet");
    i18n.add_text(Locale::De, Key::VacationOffsetLabel, "Offset");
    i18n.add_text(
        Locale::De,
        Key::VacationPerPersonHeader,
        "Pro Person · sortiert nach verbleibenden Tagen",
    );
    i18n.add_text(
        Locale::De,
        Key::VacationPerPersonShowAll,
        "Alle ({count})",
    );
    i18n.add_text(Locale::De, Key::VacationPerPersonShowLess, "Weniger");
    i18n.add_text(
        Locale::De,
        Key::AbsenceStatSickLeaveDays,
        "Krankheitstage {year}",
    );
    i18n.add_text(Locale::De, Key::AbsenceStatUnpaidDays, "Unbezahlt {year}");
    i18n.add_text(Locale::De, Key::AbsenceStatActive, "Aktive Abwesenheiten");
    i18n.add_text(
        Locale::De,
        Key::AbsenceErrorRangeInverted,
        "Enddatum liegt vor Startdatum",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceErrorSelfOverlapHeader,
        "Selbst-Überlappung",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceErrorSelfOverlapBody,
        "{category}-Eintrag von {from} bis {to} überschneidet sich. Bitte Zeitraum oder Kategorie anpassen.",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceErrorVersionConflictHeader,
        "Eintrag wurde anderswo geändert",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceErrorVersionConflictBody,
        "Bitte erneut laden, dann nochmal speichern. Deine Eingabe bleibt erhalten.",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceErrorVersionConflictReload,
        "Erneut laden",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceErrorNetwork,
        "Netzwerkfehler. Bitte erneut versuchen.",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceWarningHeaderSingular,
        "Hinweis · 1 Konflikt (nicht blockierend)",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceWarningHeaderPlural,
        "Hinweis · {count} Konflikte (nicht blockierend)",
    );
    i18n.add_text(Locale::De, Key::AbsenceWarningAcknowledgeBtn, "Verstanden");
    i18n.add_text(
        Locale::De,
        Key::AbsenceWarningOverlapsBooking,
        "Bestehende Buchung am {date} überschneidet sich mit dieser Abwesenheit.",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceWarningOverlapsManual,
        "Manuell als unverfügbar markierter Tag überschneidet sich. Nach dem Cutover ist dieser Eintrag redundant.",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceDeleteConfirmTitle,
        "Abwesenheit löschen?",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceDeleteConfirmBody,
        "Soft-Delete — der Eintrag bleibt für Audit-Logs erhalten, wird aber nicht mehr in Reports und im Shiftplan berücksichtigt.",
    );
    i18n.add_text(Locale::De, Key::AbsenceDeleteConfirmBtn, "Löschen");
    i18n.add_text(Locale::De, Key::AbsenceDeleteCancelBtn, "Abbrechen");
    i18n.add_text(Locale::De, Key::EmployeeWorkDetailsDeleteBtn, "Arbeitsvertrag löschen");
    i18n.add_text(Locale::De, Key::EmployeeWorkDetailsDeleteConfirmTitle, "Arbeitsvertrag löschen?");
    i18n.add_text(Locale::De, Key::EmployeeWorkDetailsDeleteConfirmBody, "Diesen Arbeitsvertrag wirklich löschen? Der Eintrag bleibt für Audit-Logs erhalten.");
    i18n.add_text(Locale::De, Key::EmployeeWorkDetailsDeleteConfirmBtn, "Löschen");
    i18n.add_text(
        Locale::De,
        Key::AbsenceFilterShowPast,
        "Vergangene anzeigen",
    );
    i18n.add_text(Locale::De, Key::AbsenceFilterCounter, "{n} von {m}");

    // AbsenceConvertModal (Phase 8.6: umbenannt aus CutoverManualConvert*/CutoverEdit*).
    i18n.add_text(Locale::De, Key::AbsenceConvertModalTitle, "Urlaub manuell anlegen");
    i18n.add_text(
        Locale::De,
        Key::AbsenceConvertModalHelp,
        "Du legst den Zeitraum direkt fest, statt die Heuristik raten zu lassen.",
    );
    i18n.add_text(Locale::De, Key::AbsenceConvertAmountLabel, "Betrag (h)");
    i18n.add_text(Locale::De, Key::AbsenceConvertStartLabel, "Datum von");
    i18n.add_text(Locale::De, Key::AbsenceConvertEndLabel, "Datum bis");
    i18n.add_text(Locale::De, Key::AbsenceConvertBtnSubmit, "Anlegen");
    i18n.add_text(Locale::De, Key::AbsenceConvertBtnCancel, "Verwerfen");
    i18n.add_text(
        Locale::De,
        Key::AbsenceConvertErrStartAfterEnd,
        "Startdatum muss vor oder gleich Enddatum sein.",
    );

    // Phase 8.3 — Halbtag-Support (Absence).
    i18n.add_text(Locale::De, Key::AbsenceFieldDayFraction, "Tageshälfte");
    i18n.add_text(Locale::De, Key::AbsenceDayFractionFull, "Ganztag");
    i18n.add_text(Locale::De, Key::AbsenceDayFractionHalf, "Halber Tag");
    i18n.add_text(
        Locale::De,
        Key::AbsenceFieldDayFractionFullHint,
        "Verbraucht den vollen Vertrags-Stundensatz pro Tag.",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsenceFieldDayFractionHalfHint,
        "Verbraucht 0,5 Urlaubstage pro Tag im Bereich.",
    );
    i18n.add_text(
        Locale::De,
        Key::AbsencePreviewFooterHalfDay,
        "Bei Halbtag: angezeigte Stunden sind bereits halbiert.",
    );

    // Phase 8.5 Plan 06 — Stundenbasierte Marker inline in Absence-Liste.
    i18n.add_text(Locale::De, Key::AbsenceHourlyBadge, "stundenbasiert");
    i18n.add_text(Locale::De, Key::AbsenceEditHoursAction, "Stunden bearbeiten");
    i18n.add_text(
        Locale::De,
        Key::AbsenceConvertToRangeAction,
        "In Zeitraum umwandeln",
    );
    i18n.add_text(Locale::De, Key::AbsenceHourlyAmountLabel, "Std.");
    // Phase 20 Plan 01 — UV-03: ⚠️-Indikator-Tooltip.
    i18n.add_text(
        Locale::De,
        Key::AbsenceHourlyWarnIndicator,
        "Noch nicht in einen Zeitraum umgewandelt — bitte konvertieren",
    );

    // Phase 8.5 Plan 07 — Soft-Migration-Hinweis im Working-Hours-Dialog (D-10/D-11).
    i18n.add_text(
        Locale::De,
        Key::ExtraHoursAbsenceHint,
        "Für ganze Urlaubs-/Abwesenheits-Zeiträume nutze bitte die Abwesenheits-Maske.",
    );
    i18n.add_text(Locale::De, Key::ExtraHoursAbsenceHintLink, "Zu Abwesenheiten");

    // Phase 9 — Booking-Flow Reverse-Warnings (FUI-A-05).
    i18n.add_text(
        Locale::De,
        Key::BookingWarningDialogHeaderSingular,
        "Hinweis · 1 Konflikt",
    );
    i18n.add_text(
        Locale::De,
        Key::BookingWarningDialogHeaderPlural,
        "Hinweis · {count} Konflikte",
    );
    i18n.add_text(Locale::De, Key::BookingWarningDismiss, "Hinweis schließen");
    i18n.add_text(
        Locale::De,
        Key::BookingWarningOnAbsenceDay,
        "{person} ist am {date} als {category} abwesend.",
    );
    i18n.add_text(
        Locale::De,
        Key::BookingWarningOnUnavailableDay,
        "{person} ist in KW {week}/{year} ({day}) als nicht verfügbar markiert.",
    );
    i18n.add_text(
        Locale::De,
        Key::BookingWarningPaidLimitExceeded,
        "Bezahlt-Limit überschritten ({current}/{max}).",
    );

    // Phase 23 — Slot-Kapazitäts-Editor (FUI-02).
    i18n.add_text(
        Locale::De,
        Key::MaxPaidEmployeesLabel,
        "Max. bezahlte Mitarbeiter",
    );
    i18n.add_text(Locale::De, Key::MaxPaidEmployeesHint, "Leer = kein Limit");
    i18n.add_text(
        Locale::De,
        Key::MaxPaidEmployeesOverageHint,
        "Aktuell {current} bezahlt (Limit: {limit})",
    );

    // Quick-260613-jxe — Jahresnavigation auf der Abwesenheitsseite.
    i18n.add_text(Locale::De, Key::AbsenceYearNavPrev, "Vorheriges Jahr");
    i18n.add_text(Locale::De, Key::AbsenceYearNavNext, "Nächstes Jahr");

    // Phase 22 — HR-only Mitarbeiter-Statistik-Block (STAT-01/STAT-02).
    i18n.add_text(Locale::De, Key::StatisticsHeading, "Statistik");
    i18n.add_text(
        Locale::De,
        Key::AverageWorkedHoursPerWeek,
        "Durchschnittlich gearbeitete Stunden pro Woche",
    );
    i18n.add_text(Locale::De, Key::StatisticsIncludedWeeks, "Einbezogene Wochen");
    // Phase 47 — Wochentag-Anwesenheits-Muster (RPT-02/RPT-03).
    i18n.add_text(Locale::De, Key::WeekdayShortMon, "Mo");
    i18n.add_text(Locale::De, Key::WeekdayShortTue, "Di");
    i18n.add_text(Locale::De, Key::WeekdayShortWed, "Mi");
    i18n.add_text(Locale::De, Key::WeekdayShortThu, "Do");
    i18n.add_text(Locale::De, Key::WeekdayShortFri, "Fr");
    i18n.add_text(Locale::De, Key::WeekdayShortSat, "Sa");
    i18n.add_text(Locale::De, Key::WeekdayShortSun, "So");
    i18n.add_text(
        Locale::De,
        Key::WeekdayAttendanceTooltip,
        "Anzahl Anwesenheitstage pro Wochentag und Anteil an den gezählten Kalenderwochen im Zeitraum",
    );
    i18n.add_text(
        Locale::De,
        Key::WeekdayAttendanceEmpty,
        "Keine gezählten Kalenderwochen im Zeitraum",
    );
    i18n.add_text(Locale::De, Key::WeekdayAttendanceLabel, "Anwesenheit / Tag");
    i18n.add_text(Locale::De, Key::WeekdayAttendanceColDay, "Tag");
    i18n.add_text(Locale::De, Key::WeekdayAttendanceColCount, "Anwesenheiten");
    i18n.add_text(Locale::De, Key::WeekdayAttendanceColHours, "Stunden");
    i18n.add_text(Locale::De, Key::WeekdayAttendanceColShare, "% Stunden");
    i18n.add_text(Locale::De, Key::WeekdayAttendanceRowTotal, "Σ");

    // Phase 24 — Bezahlt-Limit-Durchsetzung konfigurierbar (D-24-06, D-24-03, D-24-05).
    i18n.add_text(
        Locale::De,
        Key::SettingsPaidLimitToggleLabel,
        "Bezahlt-Limit Durchsetzung",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsPaidLimitToggleDescription,
        "Wenn aktiviert, wird das Buchen über das Bezahlt-Limit für Nicht-Schichtplaner blockiert.",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsPaidLimitToggleOn,
        "Hart (blockierend)",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsPaidLimitToggleOff,
        "Weich (nur Warnungen)",
    );
    i18n.add_text(Locale::De, Key::SettingsSaved, "Gespeichert.");
    i18n.add_text(
        Locale::De,
        Key::SettingsSaveError,
        "Einstellung konnte nicht gespeichert werden.",
    );
    i18n.add_text(
        Locale::De,
        Key::ShiftplanPaidOverageSectionHeader,
        "Bezahlt-Limit diese Woche überschritten",
    );
    i18n.add_text(
        Locale::De,
        Key::ShiftplanPaidOverageRow,
        "{slot}: {current}/{max} bezahlt",
    );
    i18n.add_text(
        Locale::De,
        Key::BookingBlockedPaidLimit,
        "Bezahlt-Limit erreicht — nur Schichtplaner können über das Limit buchen.",
    );

    // Phase 25 — Feiertags-Automatik Stichtag (D-25-06, HCFG-02).
    i18n.add_text(
        Locale::De,
        Key::SettingsHolidayAutoCreditLabel,
        "Feiertags-Automatik aktiv ab",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsHolidayAutoCreditDescription,
        "Feiertage ab diesem Datum werden automatisch angerechnet. Leer lassen = Automatik deaktiviert.",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsHolidayAutoCreditSave,
        "Datum speichern",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsHolidayAutoCreditClear,
        "Löschen (deaktivieren)",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsHolidayAutoCreditUnsetHint,
        "Nicht gesetzt — Automatik inaktiv.",
    );

    // Phase 51 — Kurzer-Tag-Slot-Kürzung Stichtag (D-51-07, SHC-06).
    i18n.add_text(
        Locale::De,
        Key::SettingsShortdayClippingLabel,
        "Kurzer-Tag-Slot-Kürzung aktiv ab",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsShortdayClippingDescription,
        "Ab diesem Datum werden Slots an Kurzen Tagen am Cutoff gekürzt (Rendering und Ist-Stunden). Leer lassen = keine Kürzung.",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsShortdayClippingUnsetHint,
        "Nicht gesetzt — Kürzung inaktiv.",
    );

    // Phase 26 — NAV-01 bidirektionale Quernavigations-Links (D-26-06).
    i18n.add_text(Locale::De, Key::NavToMyAbsences, "Meine Abwesenheiten");
    i18n.add_text(Locale::De, Key::NavToEmployeeAbsences, "Abwesenheiten von {name}");
    i18n.add_text(Locale::De, Key::NavToMyTimeAccount, "Mein Zeitkonto");
    i18n.add_text(Locale::De, Key::NavToEmployeeReport, "Zeitkonto von {name}");

    // Phase 32 — Impersonierung UI (D-32-08).
    i18n.add_text(Locale::De, Key::ImpersonateActAs, "🥸 Agieren");
    i18n.add_text(Locale::De, Key::ImpersonateBanner, "Du agierst als {user}.");
    i18n.add_text(Locale::De, Key::ImpersonateStop, "Impersonation beenden");
    i18n.add_text(
        Locale::De,
        Key::ImpersonateP10Hint,
        "Admin-only-Funktionen sind deaktiviert, solange du als Nicht-Admin agierst; Beenden ist jederzeit möglich.",
    );

    // Phase 33 — Sondertage Einstellungen Card-3 + Schichtplan-Dropdown (SPD-04).
    i18n.add_text(
        Locale::De,
        Key::SettingsSpecialDaysSectionLabel,
        "Sondertage",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsSpecialDaysSectionDescription,
        "Feiertage und Kurztage für den Schichtplan verwalten.",
    );
    i18n.add_text(Locale::De, Key::SettingsSpecialDaysYearLabel, "Jahr");
    i18n.add_text(Locale::De, Key::SettingsSpecialDaysDateLabel, "Datum");
    i18n.add_text(Locale::De, Key::SettingsSpecialDaysTypeLabel, "Typ");
    i18n.add_text(Locale::De, Key::SettingsSpecialDaysTypeHoliday, "Feiertag");
    i18n.add_text(
        Locale::De,
        Key::SettingsSpecialDaysTypeShortDay,
        "Kurzer Tag",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsSpecialDaysTimeLabel,
        "Kurztagende (Uhrzeit)",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsSpecialDaysAddBtn,
        "Sondertag anlegen",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsSpecialDaysEmptyBody,
        "Keine Sondertage in {year}. Wähle oben ein Datum, um den ersten anzulegen.",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsSpecialDaysDuplicateHint,
        "An diesem Tag ist bereits ein Sondertag eingetragen — er wird beim Anlegen ersetzt.",
    );
    i18n.add_text(Locale::De, Key::SettingsSpecialDaysDeleteBtn, "Löschen");
    i18n.add_text(
        Locale::De,
        Key::SettingsSpecialDaysDeleteError,
        "Löschen fehlgeschlagen.",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsSpecialDaysCalendarWeekAbbr,
        "KW",
    );
    i18n.add_text(Locale::De, Key::ShiftplanDayTypeHoliday, "Feiertag");
    i18n.add_text(Locale::De, Key::ShiftplanDayTypeShortDay, "Kurzer Tag");
    i18n.add_text(Locale::De, Key::ShiftplanDayTypeNone, "Nichts");
    i18n.add_text(
        Locale::De,
        Key::ShiftplanDayShortDayConfirm,
        "Uhrzeit speichern",
    );

    // Week status (KW-Status) — D-39-09
    i18n.add_text(Locale::De, Key::WeekStatusUnset, "Kein");
    i18n.add_text(Locale::De, Key::WeekStatusInPlanning, "In Planung");
    i18n.add_text(Locale::De, Key::WeekStatusPlanned, "Geplant");
    i18n.add_text(Locale::De, Key::WeekStatusLocked, "Gesperrt");
    i18n.add_text(
        Locale::De,
        Key::WeekStatusSetError,
        "Status konnte nicht gespeichert werden.",
    );
    i18n.add_text(
        Locale::De,
        Key::WeekStatusChangeAriaLabel,
        "Wochenstatus ändern",
    );

    // Phase 46 (HYG-04): Schichtplan-Struktur-Dropdown labels.
    i18n.add_text(
        Locale::De,
        Key::ShiftplanEditStructure,
        "Struktur bearbeiten",
    );
    i18n.add_text(Locale::De, Key::ShiftplanNormalMode, "Normalansicht");
    i18n.add_text(Locale::De, Key::ShiftplanNewSlot, "Neuer Slot");

    // Phase 48 (EXP-02 / EXP-03) — Nextcloud PDF-Export admin-card.
    i18n.add_text(
        Locale::De,
        Key::SettingsPdfExportTitle,
        "PDF-Export nach Nextcloud",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsPdfExportHelp,
        "Der Backend-Task rendert die Wochen-Schichtpläne als PDF und lädt sie regelmäßig nach Nextcloud hoch.",
    );
    i18n.add_text(Locale::De, Key::SettingsPdfExportEnabled, "Export aktiviert");
    i18n.add_text(Locale::De, Key::SettingsPdfExportUrl, "Nextcloud-URL");
    i18n.add_text(Locale::De, Key::SettingsPdfExportUser, "WebDAV-Benutzer");
    i18n.add_text(Locale::De, Key::SettingsPdfExportToken, "App-Token");
    i18n.add_text(
        Locale::De,
        Key::SettingsPdfExportTokenPlaceholder,
        "(unverändert, hier neues Token eintippen)",
    );
    i18n.add_text(Locale::De, Key::SettingsPdfExportTargetFolder, "Zielordner");
    i18n.add_text(Locale::De, Key::SettingsPdfExportWeeksHorizon, "Wochen-Horizont");
    i18n.add_text(Locale::De, Key::SettingsPdfExportCronSchedule, "Cron-Zeitplan");
    i18n.add_text(Locale::De, Key::SettingsPdfExportSave, "Speichern");
    i18n.add_text(
        Locale::De,
        Key::SettingsPdfExportSaveSuccess,
        "Konfiguration gespeichert",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsPdfExportSaveError,
        "Speichern fehlgeschlagen",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsPdfExportTriggerNow,
        "Jetzt exportieren",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsPdfExportTriggerNowSuccess,
        "Export angestoßen (läuft im Hintergrund)",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsPdfExportTriggerNowError,
        "Export konnte nicht angestoßen werden",
    );
    i18n.add_text(Locale::De, Key::SettingsPdfExportLastSuccess, "Letzter Erfolg:");
    i18n.add_text(Locale::De, Key::SettingsPdfExportLastError, "Letzter Fehler:");
    i18n.add_text(
        Locale::De,
        Key::SettingsPdfExportStatusEmpty,
        "Kein Lauf bisher",
    );

    // Phase 56-05 (REB-AUTO-02/04) — F4 Automatische-Freiwilligen-Umbuchung admin card.
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingTitle,
        "Automatische Freiwilligen-Umbuchung",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingHelp,
        "Bucht wöchentlich überschüssige Ehrenamt-Stunden gedeckelter Mitarbeiter automatisch um. Der Stichtag legt fest, ab welcher Woche die Automatik läuft.",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingActiveFromLabel,
        "Stichtag (aktiv ab)",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingActiveFromUnsetHint,
        "Kein Stichtag gesetzt — die Automatik ist deaktiviert.",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingBackfillTitle,
        "Einmaliger Backfill (historischer Rollout)",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingFromWeekLabel,
        "Ab Woche",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingFromWeekPlaceholder,
        "2026-W20",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingDryRun,
        "Vorschau (Dry-Run)",
    );
    i18n.add_text(Locale::De, Key::SettingsVoluntaryRebookingApply, "Anwenden");
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingColPerson,
        "Person",
    );
    i18n.add_text(Locale::De, Key::SettingsVoluntaryRebookingColWeek, "Woche");
    i18n.add_text(Locale::De, Key::SettingsVoluntaryRebookingColIst, "Ist");
    i18n.add_text(Locale::De, Key::SettingsVoluntaryRebookingColSoll, "Soll");
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingColCommitted,
        "Zugesagt",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingColExcess,
        "Überschuss",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingColWouldBook,
        "Bucht",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingColSkipped,
        "Übersprungen",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingPreviewSummary,
        "Kandidaten gesamt / bereits verarbeitet:",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingPreviewEmpty,
        "Keine Kandidaten in diesem Zeitraum.",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingRunning,
        "Backfill läuft …",
    );
    i18n.add_text(
        Locale::De,
        Key::SettingsVoluntaryRebookingError,
        "Backfill fehlgeschlagen",
    );

    // Phase 54: HR-only Freiwillig-Stunden-Konto (VOL-STAT-01/02)
    i18n.add_text(
        Locale::De,
        Key::VoluntaryHoursIstPerWeek,
        "Ehrenamt \u{00D8} / Woche",
    );
    i18n.add_text(Locale::De, Key::VoluntaryHoursSoll, "Ehrenamt Soll");
    i18n.add_text(Locale::De, Key::VoluntaryHoursDelta, "Ehrenamt Delta");
    i18n.add_text(
        Locale::De,
        Key::VoluntaryHoursFulfillment,
        "Ehrenamt Erf\u{00FC}llungsgrad",
    );

    // ─── Phase 55: Manuelle Umbuchung + HR-Alert (F3 + F5) ──────────────────
    // HR-Alert-Banner.
    i18n.add_text(
        Locale::De,
        Key::RebookingAlertBannerText,
        "Stundenkonto {balance} h bei {voluntary} h Freiwilligenarbeit \u{2014} Ausgleich m\u{00F6}glich.",
    );
    i18n.add_text(
        Locale::De,
        Key::RebookingAlertBannerAction,
        "Vorschlag pr\u{00FC}fen \u{2192}",
    );
    // Suggestion-Modal.
    i18n.add_text(
        Locale::De,
        Key::RebookingSuggestionModalTitle,
        "Umbuchungs-Vorschlag",
    );
    i18n.add_text(Locale::De, Key::RebookingColIst, "Ist");
    i18n.add_text(Locale::De, Key::RebookingColDann, "Dann");
    i18n.add_text(Locale::De, Key::RebookingRowBalance, "Stundenkonto");
    i18n.add_text(Locale::De, Key::RebookingRowVoluntaryIst, "Freiwillig Ist");
    i18n.add_text(Locale::De, Key::RebookingRowVoluntarySoll, "Freiwillig Soll");
    i18n.add_text(
        Locale::De,
        Key::RebookingRowVoluntaryDelta,
        "Freiwillig Delta",
    );
    i18n.add_text(
        Locale::De,
        Key::RebookingProposedHours,
        "Vorgeschlagene Umbuchung: {hours} h",
    );
    i18n.add_text(Locale::De, Key::RebookingApprove, "Best\u{00E4}tigen");
    i18n.add_text(Locale::De, Key::RebookingReject, "Ablehnen");
    // Manual-Rebooking-Modal.
    i18n.add_text(
        Locale::De,
        Key::ManualRebookingModalTitle,
        "Manuelle Umbuchung",
    );
    i18n.add_text(Locale::De, Key::RebookingManualTrigger, "Umbuchung anlegen");
    i18n.add_text(Locale::De, Key::RebookingDirectionLabel, "Richtung");
    i18n.add_text(
        Locale::De,
        Key::RebookingDirectionVolunteerToExtra,
        "Freiwillig \u{2192} Bezahlt",
    );
    i18n.add_text(
        Locale::De,
        Key::RebookingDirectionExtraToVolunteer,
        "Bezahlt \u{2192} Freiwillig",
    );
    i18n.add_text(Locale::De, Key::RebookingAmountLabel, "Menge (Stunden)");
    i18n.add_text(Locale::De, Key::RebookingWeekLabel, "Woche (KW)");
    i18n.add_text(Locale::De, Key::RebookingYearLabel, "Jahr");
    i18n.add_text(
        Locale::De,
        Key::RebookingPreview,
        "{direction}: {hours} h in KW {week}/{year}",
    );
    i18n.add_text(Locale::De, Key::RebookingManualSubmit, "Umbuchung anlegen");
    i18n.add_text(Locale::De, Key::RebookingCancel, "Abbrechen");
    // Fehler / Zustaende.
    i18n.add_text(
        Locale::De,
        Key::RebookingErrorSlotTaken,
        "F\u{00FC}r diese Woche existiert bereits eine Umbuchung. Bitte andere Woche w\u{00E4}hlen.",
    );
    i18n.add_text(
        Locale::De,
        Key::RebookingErrorAmount,
        "Menge muss gr\u{00F6}\u{00DF}er als 0 sein.",
    );
    i18n.add_text(
        Locale::De,
        Key::RebookingErrorGeneric,
        "Umbuchung konnte nicht ausgef\u{00FC}hrt werden.",
    );
    i18n.add_text(
        Locale::De,
        Key::RebookingSuggestionEmpty,
        "Kein offener Vorschlag.",
    );

    // VOL-LIST-01: Freiwilligen-Uebersicht unter dem Schichtplan
    i18n.add_text(Locale::De, Key::VolunteerOverviewTitle, "Freiwillige");

}
