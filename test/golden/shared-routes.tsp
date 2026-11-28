import "@typespec/http";
using Http;

@service
namespace SharedRoutes;

model Item {
  name: string;
}

@sharedRoute
@post
@route("/items")
op createFromJson(@header contentType: "application/json", @body body: Item): Item;

@sharedRoute
@post
@route("/items")
op createFromForm(@header contentType: "application/x-www-form-urlencoded", @body body: Item): Item;

@sharedRoute
@get
@route("/items")
op listAll(@query kind?: "all"): Item[];
