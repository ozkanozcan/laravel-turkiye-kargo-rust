# Sources

What the carrier data of this crate rests on. Checked on **2026-12-02** by opening each carrier's own public website in
a browser and by fetching its pages. No carrier documentation, WSDL file or private API description was used or is
included. `fixtures/tracking.json` holds the cases built from this file and is shared with the PHP package.

## Tracking pages

`prefill = true` means the page opens the result when the number is in the URL. `prefill = false` means the number is
typed into a form (often with a captcha), so the page URL is stored without the number.

| Carrier | Stored URL | Prefill | What was checked |
| --- | --- | --- | --- |
| `yurtici` | `https://www.yurticikargo.com/tr/online-servisler/gonderi-sorgula?code={number}` | yes | Opened the page with `?code=1234567890`: the tracking form is a GET form, its `shippingCode` field (type number, max length 16, "Gönderi Kodunu Giriniz") came up filled with the number, and the page answered "bir kargo bulunamadı" for the made-up number. |
| `aras` | `https://kargotakip.araskargo.com.tr/mainpage.aspx?code={number}` | yes | The tracking box on `araskargo.com.tr` is a script-driven field ("Kargo takip numarası", button "Takip Et"); its target URL could not be read from the page. Aras's own tracking host `kargotakip.araskargo.com.tr` answers `mainpage.aspx?code=...` with a form that posts to `./mainpage.aspx?code=...` and the result text "Girdiğiniz bilgiler için bir sonuç bulunamamıştır." for a made-up number. The link from the main site to this host was not observed, so this entry is the least certain of the prefilling ones. |
| `mng` | `https://www.dhlecommerce.com.tr/gonderitakip` | no | `mngkargo.com.tr` redirects to `dhlecommerce.com.tr`. The page has two POST forms (`/CargoTracking/ECommerce`) with an anti-forgery token and a 4 character captcha: "Gönderi Numarası" (max length 12) and the e-commerce "Sipariş Takip No" (3 to 30 characters, name `takipNo`). **`https://track.dhlecommerce.com.tr/` is not a tracking page**: it is the landing page of the "MNG Kargo ShipTrack API" for customers with credentials, so it is not used. |
| `ptt` | `https://www.ptt.gov.tr/` | no | `https://gonderitakip.ptt.gov.tr/` answers `302` to `https://ptt.gov.tr/` (then `www.ptt.gov.tr`), and every other path of that host did too. The tracking box ("Gönderi takip no giriniz") is on the home page; its script posts the number with a captcha token to PTT's API, with no page URL for a result. |
| `surat` | `https://www.suratkargo.com.tr/KargoTakip/` | no | The page "Kargo Takip Ekranı" ("Kargom Nerede") loads. Its field is named `kargotakipno`, but `?kargotakipno=...` leaves the field empty, and the form needs a security code (captcha). |
| `ups_tr` | `https://www.ups.com/track?loc=tr_TR&tracknum={number}` | yes | In a browser the URL loads "Tracking \| UPS - Türkiye" and keeps `tracknum` in the address (UPS adds `&requester=ST/trackdetails`). The page is an application: the field's content was not read back, so the number being taken from the URL rests on UPS's own tracking links. Plain HTTP clients get `403 Access Denied` from this host. |
| `trendyol_express` | `https://kargotakip.trendyol.com/?orderNumber={number}` | yes | On `trendyolexpress.com` the field "Takip Numarası" opens `https://kargotakip.trendyol.com?orderNumber=<number>&utm_source=tex-website-delivery-search` when Enter is pressed (read from the page's `window.open` call). `kargotakip.trendyol.com/?orderNumber=...` answers `200` with the page "Gönderi Takip". The `utm_source` parameter is left out. |
| `kolaygelsin` | `https://kolaygelsin.com/tracking` | no | The menu entry "Kargo/Gönderi Takip" leads to this page; the field is "Takip No / Sipariş No". The site's own deep links use an encoded `hash` parameter, not the plain number, so nothing is prefilled. |
| `hepsijet` | none | - | `hepsijet.com` answers plain HTTP clients with `403`, and in the browser pane only an empty shell rendered. No tracking page URL could be verified. |
| `sendeo` | none | - | `sendeo.com.tr` presents a TLS certificate this machine does not trust (`ERR_CERT_AUTHORITY_INVALID`); nothing was fetched. Not verified. |

Display names and websites are the carriers' own, as seen on these sites. Carrier names are used only to identify the
services.

## Detection rules

`detect` returns every rule that matches the normalized number (ASCII whitespace removed, upper-cased, 3 to 40 letters
and digits), most confident first. Confidence is an integer percent and never above 90. Formats are mostly not
published, so most rules are low-confidence and overlap on purpose.

| Rule | Carrier | Confidence | Source |
| --- | --- | --- | --- |
| `1Z` followed by 16 letters or digits (18 characters) | `ups_tr` | 85 | UPS's well known "1Z" tracking number format. Observed, not re-checked in this session (the UPS site refuses plain HTTP clients). |
| Two letters, nine digits, `TR` (13 characters) | `ptt` | 85 | The UPU S10 article identifier with Turkey's country code. S10 is a public standard; whether PTT cargo uses it for every parcel is unverified. |
| 12 digits | `mng` | 40 | The "Gönderi Numarası" field of the DHL eCommerce / MNG tracking form has max length 12. That the number is always 12 digits is an assumption. |
| 13 digits starting with `7` | `trendyol_express` | 35 | Observed, unverified. |
| 10 to 16 digits | `yurtici` | 30 | The `shippingCode` field of Yurtiçi's tracking form is a number field with max length 16. The lower bound is an assumption. |
| 10 to 13 digits | `aras` | 20 | Observed, unverified. |
| 10 to 12 digits | `surat` | 15 | Observed, unverified. |

`Carrier::accepts` (used by the validation rule) only applies limits stated on the carrier's own forms: Yurtiçi accepts
digits only, 16 at most; MNG / DHL eCommerce accepts 3 to 30 characters (the "Sipariş Takip No" field).

No rule exists for `hepsijet`, `kolaygelsin` and `sendeo`: no format could be found.

## Re-checking

Carrier sites change. Before a release, open each page above again, update this file and `fixtures/tracking.json`
(and `Carrier::tracking_page`), and run the tests of both packages.
