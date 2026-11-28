import "@typespec/http";
using Http;

@service
namespace Plain;

model Greeting { message: string; }

@get @route("/hello")
op greet(): Greeting;
