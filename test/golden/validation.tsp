import "@typespec/http";
using Http;

@service
namespace Validation;

model Widget {
  @minLength(2) @maxLength(8) name: string;
  @pattern("^[a-z]+$") slug: string;
  @minValue(1) @maxValue(100) count: int32;
  @minValueExclusive(0) @maxValueExclusive(1) ratio?: float64;
  @minItems(1) @maxItems(3) tags: string[];
}

@get
@route("/widgets/{id}")
op getWidget(
  @path @minLength(3) @maxLength(12) @pattern("^[a-z0-9]+$") id: string,
  @query @minValue(1) @maxValue(50) limit?: int32,
): Widget;

@post
@route("/widgets")
op createWidget(@body widget: Widget): Widget;
