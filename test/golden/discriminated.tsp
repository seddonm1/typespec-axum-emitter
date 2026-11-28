import "@typespec/http";
import "@typespec/openapi";
import "@typespec/openapi3";
using Http;
using TypeSpec.OpenAPI;

@service
namespace Discriminated;

model Text {
  type: "text";
  text: string;
}

model Image {
  type: "image" | "picture";
  url: string;
}

@extension("x-openapi-discriminator", #{ propertyName: "type" })
@oneOf
union Part {
  Text,
  Image,
}

model Message { part: Part; }

@post @route("/messages")
op postMessage(@body message: Message): Message;
