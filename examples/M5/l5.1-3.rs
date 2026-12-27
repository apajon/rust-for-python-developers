fn optional(s: Option<&str>)
    -> Result<Option<f64>, std::num::ParseFloatError>
{
    s.map(|text| text.parse::<f64>()).transpose()
}
