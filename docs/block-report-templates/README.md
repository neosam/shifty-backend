# Block Report Templates

This directory contains sample Tera templates for the Block Report Service. These templates can be used to generate various types of reports based on shift block data.

## Available Templates

### 1. `unsufficiently_booked_blocks.tera`
**Purpose**: Comprehensive report showing all unsufficiently booked blocks for the next three weeks

**Features**:
- Summary statistics for each week
- Detailed block listings organized by week
- Visual statistics showing distribution by day of week
- Action items and recommendations
- Uses emojis for better visual presentation

**Use Case**: HR managers who need a detailed overview of staffing gaps

### 2. `email_notification.tera`
**Purpose**: Email-friendly format for automated notifications about staffing gaps

**Features**:
- Subject line included
- Professional email format
- Prioritizes current week urgent items
- Clear action items
- Suitable for automated email systems

**Use Case**: Automated daily/weekly emails to management about staffing status

### 3. `simple_text_report.tera`
**Purpose**: Minimal, compact text report for quick viewing

**Features**:
- Very concise format
- No decorations or extra formatting
- Good for SMS, chat messages, or terminals
- Shows only essential information

**Use Case**: Quick status checks, mobile notifications, or integration with other systems

### 4. `csv_export.tera`
**Purpose**: CSV format for data export and analysis

**Features**:
- Standard CSV format with headers
- Can be imported into Excel or other spreadsheet applications
- Suitable for further data analysis
- Machine-readable format

**Use Case**: Data export for analysis, integration with other HR systems

### 5. `unsufficiently_booked_blocks_german.tera`
**Purpose**: German language version of the comprehensive report

**Features**:
- Complete German translation
- German date format (dd.mm.yyyy)
- German day names (Montag, Dienstag, etc.)
- Proper German time format (HH:MM Uhr)
- German terminology for HR/scheduling

**Use Case**: German-speaking organizations or multi-language support

### 6. `german_date_format_example.tera`
**Purpose**: Simple example demonstrating German date formatting

**Features**:
- Minimal template focusing on date/time formatting
- Shows conversion from ISO format to German format
- Useful as a reference for custom templates

**Use Case**: Template development reference, German localization

### 7. `german_shift_gaps.tera`
**Purpose**: German informal notification format for team communication

**Features**:
- Friendly German greeting ("Hallo zusammen")
- Casual tone suitable for team chats/emails
- Short date format (dd.mm without year)
- Clean bullet-point list format
- Compact output perfect for messaging

**Use Case**: Team notifications, Slack/Teams messages, informal emails

**Example Output**:
```
Hallo zusammen,
wir hätten noch ein paar Lücken im Schichtplan. Und zwar:
- Montag, 18.08 von 12:00 Uhr bis 16:00 Uhr
- Mittwoch, 20.08 von 17:00 Uhr bis 19:00 Uhr
```

## Template Variables Available

All templates have access to the following variables:

### Week Information
- `current_week`: Current week number (1-53)
- `current_year`: Current year
- `next_week`: Next week number
- `next_year`: Year for next week
- `week_after_next_week`: Week after next number
- `week_after_next_year`: Year for week after next

### Block Arrays
- `current_week_blocks`: Array of unsufficiently booked blocks for current week
- `next_week_blocks`: Array of unsufficiently booked blocks for next week
- `week_after_next_blocks`: Array of unsufficiently booked blocks for week after next
- `unsufficiently_booked_blocks`: Combined array of all blocks across three weeks

### Block Object Properties
Each block object in the arrays contains:
- `year`: Year of the block
- `week`: Week number of the block
- `sales_person_name`: Name of assigned employee (may be null/empty)
- `day_of_week`: Day name (e.g., "Monday", "Tuesday")
- `from`: Start time as string (e.g., "9:00:00.0")
- `to`: End time as string (e.g., "17:00:00.0")
- `date`: Full date as string (e.g., "2024-08-19")

## How to Use These Templates

1. **Upload Template to System**:
   ```bash
   # Use the text template API to create a new template
   POST /text-template
   {
     "name": "Weekly Staffing Report",
     "template_type": "block_report",
     "template_text": "<contents of template file>"
   }
   ```

2. **Generate Report**:
   ```bash
   # Use the block report API with the template ID
   POST /block-report/{template_id}
   ```

3. **Customize Templates**:
   - Copy any template as a starting point
   - Modify the Tera syntax to fit your needs
   - Test with sample data before deploying

## Tera Template Syntax Quick Reference

- `{{ variable }}`: Output a variable
- `{% if condition %}...{% endif %}`: Conditional blocks
- `{% for item in array %}...{% endfor %}`: Loops
- `| length`: Filter to get array length
- `| filter(attribute="field", value="value")`: Filter arrays
- `| date(format="%Y-%m-%d")`: Format dates — the input has to be a date,
  so use `{{ now() | date(...) }}`, not `{{ "now" | date(...) }}`
- `{% for _i in range(end=number) %}text{% endfor %}`: Repeat text
- `| split(pat="-")`: Split string by delimiter
- `| reverse`: Reverse array order
- `| join(sep=".")`: Join array elements
- `| truncate(length=8, end="")`: Truncate strings

**Engine version:** these templates run on Tera 2.4. An undefined variable is
a render error now, not empty text — write `{{ maybe or "" }}` where a value
can be missing. Tera 1's filter set is kept available by the backend; the full
list of what changed anyway is in
[F10 section 10](../features/F10-templates-communication.md).

## German Date and Time Formatting

Since the block dates come as ISO format strings (e.g., "2025-08-17"), you can convert them to German format using Tera filters:

### Convert ISO Date to German Format (dd.mm.yyyy)
```tera
{{ block.date | split(pat="-") | reverse | join(sep=".") }}
```
This converts "2025-08-17" to "17.08.2025"

### German Day Names
```tera
{% if block.day_of_week == "Monday" %}Montag
{% elif block.day_of_week == "Tuesday" %}Dienstag
{% elif block.day_of_week == "Wednesday" %}Mittwoch
{% elif block.day_of_week == "Thursday" %}Donnerstag
{% elif block.day_of_week == "Friday" %}Freitag
{% elif block.day_of_week == "Saturday" %}Samstag
{% elif block.day_of_week == "Sunday" %}Sonntag
{% endif %}
```

### German Time Format (without microseconds)
```tera
{{ block.from | truncate(length=5, end="") }} Uhr
```
This converts "09:30:00.0" to "09:30 Uhr"

### Complete German Date/Time Example
```tera
{% for block in current_week_blocks %}
{% if block.day_of_week == "Sunday" %}Sonntag{% elif block.day_of_week == "Monday" %}Montag{% endif %}, {{ block.date | split(pat="-") | reverse | join(sep=".") }}
{{ block.from | truncate(length=5, end="") }} - {{ block.to | truncate(length=5, end="") }} Uhr
{% endfor %}
```
Output: "Sonntag, 17.08.2025\n09:30 - 17:30 Uhr"

## Current Limitations

**Note**: The current implementation focuses on unsufficiently booked blocks (gaps in scheduling). It does not provide:
- Individual employee schedules
- Current user's personal blocks
- Fully booked blocks
- Historical data

To add support for current user blocks, the BlockReportService would need to be enhanced to:
1. Identify the current user from the authentication context
2. Fetch blocks for that specific user
3. Add them to the template context

## Examples of Custom Templates

### Manager Dashboard View
```tera
STAFFING DASHBOARD - {{ now() | date(format="%B %d, %Y") }}
================================================
{% set total_gaps = unsufficiently_booked_blocks | length %}
{% set urgent_gaps = current_week_blocks | length %}

ALERTS: {% if urgent_gaps > 0 %}🔴 {{ urgent_gaps }} URGENT{% else %}🟢 ALL CLEAR{% endif %}

This Week: {{ current_week_blocks | length }} gaps
Next Week: {{ next_week_blocks | length }} gaps  
Following Week: {{ week_after_next_blocks | length }} gaps
```

### Slack/Teams Notification
```tera
{% if current_week_blocks | length > 0 %}:warning: *Urgent Staffing Alert*
We have {{ current_week_blocks | length }} unfilled shifts this week:
{% for block in current_week_blocks %}• {{ block.day_of_week }} {{ block.from }}-{{ block.to }}
{% endfor %}
Please check the scheduling system.{% else %}:white_check_mark: All shifts covered this week!{% endif %}
```

## Tips for Template Development

1. **Test with Edge Cases**: Empty arrays, single items, many items
2. **Consider Output Format**: HTML needs escaping, CSV needs proper quoting
3. **Keep It Maintainable**: Use clear variable names and comments
4. **Performance**: Avoid complex nested loops for large datasets
5. **Internationalization**: Consider using date/time formats appropriate for your locale

## Support

For questions about template development or the Block Report Service, please contact your system administrator or refer to the main Shifty Backend documentation.