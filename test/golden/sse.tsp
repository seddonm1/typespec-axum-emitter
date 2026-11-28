import "@typespec/http";
using Http;

@service
namespace Sse;

model Tick {
  sequence: int32;
}

@get
@route("/ticks")
op ticks(): {
  @header contentType: "text/event-stream";
  @body body: Tick;
};
