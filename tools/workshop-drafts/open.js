// An explicit click on the browser toolbar opens the ordinary upload page.
chrome.action.onClicked.addListener(() => {
  chrome.tabs.create({url:'https://workshop.solidcraft.io/publish'});
});
