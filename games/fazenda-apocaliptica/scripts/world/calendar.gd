class_name Calendar
extends RefCounted
## Pure calendar maths (day numbers start at 1). A week has 7 days, a month 4 weeks (28 days), a year 4 months
## (one per season, used from V008). Names are data.

const DAYS_PER_WEEK := 7
const WEEKS_PER_MONTH := 4
const MONTHS_PER_YEAR := 4
const WEEKDAYS: Array[String] = ["Segunda", "Terça", "Quarta", "Quinta", "Sexta", "Sábado", "Domingo"]


static func weekday_index(day: int) -> int:
	return posmod(day - 1, DAYS_PER_WEEK)


static func weekday_name(day: int) -> String:
	return WEEKDAYS[weekday_index(day)]


static func week_of_month(day: int) -> int:
	return posmod(day - 1, DAYS_PER_WEEK * WEEKS_PER_MONTH) / DAYS_PER_WEEK + 1


static func month_of_year(day: int) -> int:
	return posmod(day - 1, DAYS_PER_WEEK * WEEKS_PER_MONTH * MONTHS_PER_YEAR) / (DAYS_PER_WEEK * WEEKS_PER_MONTH) + 1


static func year_of(day: int) -> int:
	return (day - 1) / (DAYS_PER_WEEK * WEEKS_PER_MONTH * MONTHS_PER_YEAR) + 1


static func label(day: int) -> String:
	return "Dia %d (%s)" % [day, weekday_name(day)]
