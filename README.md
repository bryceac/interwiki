# interwiki

**Version:** 0.1.5

**Author:** Bryce Campbell

**Copyright:** 2026 Bryce Campbell

**License:** see LICENSE

**Description:** A Rust library that enables interwiki link parsing.

## Notes

This project has been tested on Pop! OS 24.04, which is equivalent to Ubuntu 24.04, with Rust 1.93. It is unknown if it will work with any versions earlier than that.

### Version History

<dl>
  <dt style="font-weight:bold">0.1</dt>
  <dd>
    <p>Initial release.</p>
    <p>Released 12/2/202
  </dd>
  <dt style="font-weight:bold">0.1.1</dt>
  <dd>
    <p>remove forgotten debug print statement.</p>
    <p>Released 12/2/2026 5:51 P.M. Pacific</p>
  </dd>
  <dt style="font-weight:bold">0.1.2</dt>
  <dd>
    <p>deal with warnings</p>
    <p>Released 12/2/2026 5:56 P.M. Pacific</p>
  </dd>
  <dt style="font-weight:bold">0.1.3</dt>
  <dd>
    <p>deal with bug that causes issues with rendering.</p>
    <p>Released 12/2/2026 8:58 P.M. Pacific</p>
  </dd>
  <dt style="font-weight:bold">0.1.4</dt>
  <dd>
    <p>reduce amount of code and fix bug that crops up when prefix has not been defined.</p>
    <p>Released 12/4/2026</p>
  </dd>
  <dt style="font-weight:bold">0.1.5</dt>
  <dd>
    <p>clean up code</p>
    <p>Released 12/4/2026 9:45 P.M. Pacific</p>
  </dd>
</dl>

### Questions

<ol>
  <li>
    <dl>
      <dt style="font-weight:bold">Why create this crate?</dt>
      <dd>
        <p>I have a <a href="https://kurama.cc">static site generator</a> that I wrote myself, and I wanted to have the ability to create links easily, 
          particularly as easily <a href="https://www.mediawiki.org/wiki/MediaWiki">MediaWiki</a> allows.</p>
        <p>However, when I went looking around, I couldn't find a crate offering that capability, though there were plenty of parsers and other crates that 
          supported wikitext as found on Wikipedia and other wikis that utilize MediaWiki.</p>
        <p>As a result, I decided to take it upon myself to make this crate, so that I could easily integrate it into my custom static site generator and, 
          hopefully, allow others to do the same, without pulling in a parsing library for all of wikitext.</p>
      </dd>
    </dl>
  </li>
  <li>
    <dl>
    <dt style="font-weight:bold">Are there any prefixes included out of the box?</dt>
    <dd>
      <p>While many other plugins that implement this kind of capability do include prefixes, this does not, as the intention is for the user of this crate to specify those themselves.</p>
      <p>However, things are very flexible, in terms of how prefixes are specified, as this crate exposes only one function that expects to be given a hash map with the prefixes.</p>
      <p>As long as the prefix is set as the key and a URL template is specified as the value, things should work as expected. 
        You are free to determine whether the keys are loaded from a file or hard coded into your program.</p>
    </dd>
    </dl>
  </li>
</ol>

### Limitations

Because spaces are replaced with underscores, this crate cannot be used for linking to search result as simply as you would run a search in Google, 
though you can structure things when making query so that doesn't become a problem.

Also, although you are not limited to the number of colons in an interwiki link, only the first two items and the last set of items separated by colons are read, 
with the second being language code and the first being the site prefix, which must match a key in the hash map you provide.

Other than that, there are no known limitations.

### Usage

using this crate is as simple as doing something like the following:

<pre>
  let mut legend: HashMap<String, String> = HashMap::new();
  legend.insert("w".to_owned(), "https://{lang}.wikipedia.org/wiki/{query}".to_owned());
  let car_article = "[[w:en:Car]]"
  let content = interwiki::parser(car_article, &legend);

  println!("{}", content);
</pre>

When you specify a prefix, the URL must have at least **{query}**, as that is the place holder for the page or item you asked for.

The **{lang}** in the example is where the ISO 639 language code is placed, if you have something like the above.

With the example above, the parser will feed you a link with **Car** as the link text.

However, if you want to have different text for your link text, you can specify that with **|** like this:

<pre>
  [[w:en:Car | Ford]]
</pre>

It doesn't matter if there are spaces like there are seen above or not, as unnecessary white space is removed while the link is being created.

in the example seen, **Ford** will become the link text instead of **Car**.

### Contributing

If you would like to help make this crate even better, especially if you want it to operate even more as it is described [here](https://www.mediawiki.org/wiki/Manual:Interwiki), 
feel free to fork this repo and make a pull request.

All contributed code is to be licensed under the same license as this project.

### Support

While I have been programming in Rust more often lately, I do not consider my abilities to be all that great, so expect to be on your own.

However, I will try my best to help you as I possibly can if you email me at the address below:

tonyhawk2100@gmail.com
