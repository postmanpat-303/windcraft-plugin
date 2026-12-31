"""English labels and grouping rules for Natural Earth 5.1.2."""

import unicodedata


def order(name):
    return "".join(ch for ch in unicodedata.normalize("NFKD", name.casefold())
                   if not unicodedata.combining(ch)).strip()


def country_name(row):
    return {
        "BHS": "Bahamas", "CHN": "China", "CYN": "Northern Cyprus",
        "GMB": "Gambia", "PGA": "Spratly Islands", "USA": "United States",
    }.get(row["adm0_a3"], row["name_en"])


# Some features share an English label even though the source's local name,
# GeoNames, division type or subdivision code identifies a different place.
# Use feature IDs so the corrections do not affect other places of the same name.
LABELS = {
    "AFG-1753": "Daykundi", "AFG-1769": "Panjshir",
    "ARG-1295": "Buenos Aires Province", "ARG-5493": "Buenos Aires City",
    "AZE-1735": "Lachin", "AZE-5562": "Lankaran City", "AZE-5566": "Yevlakh City",
    "BGR-2244": "Sofia Province", "BGR-2243": "Sofia City",
    "BLR-2345": "Minsk Region", "BLR-4825": "Minsk City",
    "BMU-5137": "Hamilton Parish", "BMU-5134": "City of Hamilton",
    "GBR-2108": "Wirral", "GBR-4809": "City of London", "GBR-5669": "St Helens",
    "HRV-1588": "Zagreb County", "HRV-1589": "City of Zagreb",
    "HUN-3158": "Veszprém County", "HUN-4909": "Veszprém City",
    "ITA-5367": "Genoa", "ITA-5459": "South Tyrol",
    "KAZ-3207": "Almaty Region", "KAZ-4829": "Almaty City",
    "KHM-1787": "Kampong Speu", "MDA-1645": "Rîbnița",
    "MOZ-1927": "Maputo Province", "MOZ-5854": "Maputo City",
    "MUS-5190": "Port Louis City", "MUS-5189": "Port Louis District",
    "MWI-1194": "Karonga", "PAN-1958": "Bocas del Toro",
    "PER-591": "Lima Region", "PER-587": "Lima Province",
    "PHL-5527": "Cotabato City", "PHL-5522": "Cebu City", "PHL-5526": "Iloilo City",
    "PNG-1245": "Bougainville", "RUS-2399": "Altai Krai",
    "RUS-2364": "Moscow Region", "RUS-2365": "Moscow City",
    "RUS-2613": "Jewish Autonomous Region", "SYC-5210": "Grand'Anse Mahé",
    "SVN-939": "Krško", "TJK-368": "Districts of Republican Subordination",
    "TTO-50": "Eastern Tobago", "TTO-5090": "Western Tobago",
    "TWN-1161": "Hsinchu City", "TWN-1171": "Chiayi City",
    "UGA-3371": "Kiruhura", "UKR-321": "Kyiv Region", "UKR-4826": "Kyiv City",
    "USA-3556": "District of Columbia",
    "UZB-372": "Tashkent Region", "UZB-4828": "Tashkent City",
    "VNM-497": "Đồng Nai", "VNM-451": "Bắc Kạn", "VNM-461": "Hưng Yên",
    "YEM-3498": "Sanaa City",
}


def region_name(code, row):
    name = row["name_en"] or row["name"]
    if code == "IRL" and row["iso_3166_2"] == "IE-D":
        return "Dublin"
    if code == "GUY":
        return row["gn_name"].removesuffix(" Region")
    if code == "MDG" or (code == "LVA" and name == "Valmiera"):
        return row["name"]
    if code == "LVA" and row["type_en"] == "Republican City":
        return name + " City"
    return LABELS.get(row["adm1_code"], name)


def group(code, rows):
    # Omit unnamed scraps and single subdivisions that repeat the whole area.
    # Multiple Irish features share one traditional county code. Sum areas
    # and wind integrals first, never already-rounded subdivision means.
    named = [(r, t) for r, t in rows if r["name_en"] or r["name"]]
    if len(named) < 2:
        return {}
    regions = {}

    def add(name, values, merge=False):
        if name in regions and not merge:
            raise ValueError(f"Duplicate label {code} {name}")
        regions[name] = regions.get(name, 0) + values

    for row, totals in named:
        name = region_name(code, row)
        merge = code == "IRL" or (code, name) in {("MDA", "Transnistria"), ("SVN", "Krško")}
        add(name, totals, merge)
        if code == "GBR":
            add(row["geonunit"], totals, True)
            if row["region"] == "Greater London":
                add("Greater London", totals, True)
    if len(set(map(order, regions))) != len(regions):
        raise ValueError(f"Ambiguous label in {code}")
    return regions
