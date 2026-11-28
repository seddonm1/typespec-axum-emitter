import "@typespec/http";
using Http;

@service
@useAuth(BearerAuth)
namespace Bearer;

model Item {
  @minLength(1) @maxLength(20) name: string;
  @minValue(0) count?: int32;
}

@get @route("/items/{id}")
op getItem(@path id: string): Item;

@post @route("/items")
op createItem(@body item: Item): Item;
