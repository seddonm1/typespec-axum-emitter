import "@typespec/http";
using Http;

@service
namespace Docs;

model Limits {
  /**
   * | Name  | Limit |
   * | ----- | ----- |
   * | Tags	per rule | 20	|
   */
  note: string;
}

@get @route("/limits")
op limits(): Limits;
