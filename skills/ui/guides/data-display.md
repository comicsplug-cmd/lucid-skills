---
id: data-display
component: data-display
domain: ui
summary: Choose the chart that answers the question, and label the axes so the answer is readable without a caption.
load_when: Showing numbers — "the dashboard has fourteen charts and nobody can tell what any of them mean".
bends_when: the chart is the only access to the data — a shape that reads instantly but cannot be read exactly fails the reader who needs the number
sources: [material, refactoring-ui, smartpatterns]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A chart encodes a comparison, and the encoding decides which questions can be asked.** A pie removes length comparison; a sparkline removes values. → Choose the form from the question before choosing from the library.

**A shape read instantly is rarely read exactly.** Area and angle give a quick impression but no reader can recover the number from them. → Put the exact value beside the chart when the chart is the only access to the data.

**An axis without a zero is a claim about magnitude.** Cropping a bar axis turns a two-percent change into a cliff. → Start bar axes at zero and label any crop on a line chart.

**A number without a unit is a riddle.** The reader supplies the unit from memory, which is how milliseconds become seconds. → Put the unit on the axis.

**An empty chart is not a zero.** A flat line at zero says the measurement was taken and was zero, where "no data" says nothing was measured. → Design the empty and loading states as distinct from any value.

## What good looks like

Each chart answers one question, and the reader gets it without reading a caption. Axes carry units, values are rounded to the precision that matters, and the empty and loading states are designed rather than left blank.

## How to

1. Choose by the question, not by the data: comparison across categories is a bar, change over time is a line, composition is a stacked bar, distribution is a histogram. A pie chart is a bar chart with the comparison removed.
2. Start bar axes at zero. Line charts may crop the axis when the variation is small, and only if the crop is labelled — otherwise a 2% change looks like a collapse.
3. Label the unit on the axis, not in the title: "Latency (ms)". A number without a unit is a riddle.
4. Round to the precision the decision needs. 47.382% of a survey of 90 people is false precision; 47% is honest.
5. Reduce to the signal: remove gridlines that are not needed, drop the legend when direct labels fit, and use one accent colour for the series that matters.
6. Design the empty, loading and error states of every chart. An empty chart looks like zero, which is a different and often wrong statement.
7. Put the number next to the chart when there is one number that matters. A dashboard of sparklines with no headline value is decoration.

## Worked example

```
×  pie chart, 9 slices, no labels, "Revenue"
✓  horizontal bar, sorted descending, value + % at the end of each bar
```

## Variations

- **Tables** beat charts when the reader needs exact values or will copy them; sort by the column that answers the question.
- **Sparklines** suit trend at a glance inside a row; they cannot carry a comparison.
- **Colour** must not be the only encoding — pair series with direct labels, shapes or position for anyone who cannot distinguish the hues.
- **Real-time dashboards** need a stated refresh interval and a "last updated" time, or the reader assumes they are looking at now.

## Where this bends

Assumes the chart is read approximately. Where it is the only access to the data, a shape that reads instantly
but cannot be read exactly fails the reader who needs the number. `refactoring-ui`

## Signals you got it wrong

- A pie chart with nine slices.
- A bar chart with a truncated y-axis, making a small change look like a cliff.
- Axis labels with no unit, or a unit in the legend only.
- An empty chart that renders as a flat line at zero.
- A dashboard whose charts were chosen by what the charting library makes easy.
