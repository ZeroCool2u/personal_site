use worker::*;

#[event(fetch)]
async fn fetch(req: Request, _env: Env, _ctx: Context) -> Result<Response> {
    let mut res = Response::ok(format!(
        "UNDER CONSTRUCTION\n\nA Rust Worker answered {}.\n",
        req.path()
    ))?;
    res.headers_mut()
        .set("content-type", "text/plain; charset=utf-8")?;
    Ok(res)
}
