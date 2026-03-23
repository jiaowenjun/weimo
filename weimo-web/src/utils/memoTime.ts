const isLeapYear = (year: number) => {
  if (!Number.isInteger(year)) return false
  if (year % 400 === 0) return true
  if (year % 100 === 0) return false
  return year % 4 === 0
}

const ordinalToMonthDay = (year: number, ordinalDay: number) => {
  const monthDays = [
    31,
    isLeapYear(year) ? 29 : 28,
    31,
    30,
    31,
    30,
    31,
    31,
    30,
    31,
    30,
    31,
  ]

  let remaining = ordinalDay
  for (let monthIndex = 0; monthIndex < monthDays.length; monthIndex++) {
    const days = monthDays[monthIndex]
    if (days === undefined) return null
    if (remaining <= days) {
      return { monthIndex, day: remaining }
    }
    remaining -= days
  }
  return null
}

export const memoUtcArrayToIso = (input: unknown): string | null => {
  if (!Array.isArray(input)) return null

  const year = input[0]
  const ordinalDay = input[1]
  const hour = input[2]
  const minute = input[3]
  const second = input[4]
  const nanosecond = input[5]
  const offsetHour = input[6] ?? 0
  const offsetMinute = input[7] ?? 0
  const offsetSecond = input[8] ?? 0

  const allNumbers = [
    year,
    ordinalDay,
    hour,
    minute,
    second,
    nanosecond,
    offsetHour,
    offsetMinute,
    offsetSecond,
  ].every((v) => typeof v === 'number' && Number.isFinite(v))
  if (!allNumbers) return null

  if (!Number.isInteger(year)) return null
  if (!Number.isInteger(ordinalDay) || ordinalDay < 1 || ordinalDay > (isLeapYear(year) ? 366 : 365))
    return null
  if (!Number.isInteger(hour) || hour < 0 || hour > 23) return null
  if (!Number.isInteger(minute) || minute < 0 || minute > 59) return null
  if (!Number.isInteger(second) || second < 0 || second > 60) return null
  if (!Number.isInteger(nanosecond) || nanosecond < 0 || nanosecond > 999_999_999) return null

  const monthDay = ordinalToMonthDay(year, ordinalDay)
  if (!monthDay) return null

  const ms = Math.floor(nanosecond / 1_000_000)
  const utcMs = Date.UTC(year, monthDay.monthIndex, monthDay.day, hour, minute, second, ms)
  const offsetSeconds = offsetHour * 3600 + offsetMinute * 60 + offsetSecond
  const instantMs = utcMs - offsetSeconds * 1000
  const date = new Date(instantMs)
  if (Number.isNaN(date.getTime())) return null
  return date.toISOString()
}
